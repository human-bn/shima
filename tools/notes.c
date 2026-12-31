/*
 * This file is an addition of ours to FFmpeg and has its license.
 *
 * FFmpeg is free software; you can redistribute it and/or
 * modify it under the terms of the GNU Lesser General Public
 * License as published by the Free Software Foundation; either
 * version 2.1 of the License, or (at your option) any later version.
 *
 * FFmpeg is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
 * Lesser General Public License for more details.
 *
 * You should have received a copy of the GNU Lesser General Public
 * License along with FFmpeg; if not, write to the Free Software
 * Foundation, Inc., 51 Franklin Street, Fifth Floor, Boston, MA 02110-1301 USA
 */

/*
 * Takes the notes out of a video that is copied without a new encoding. Cameras and programs write places,
 * names and settings beside the pictures. Only what stands in the lists below is kept: captions, colors, and
 * what a player needs. The pictures themselves are never touched. Whatever cannot be read is an error.
 */

#include <string.h>

#include "libavutil/buffer.h"
#include "libavutil/intreadwrite.h"
#include "libavutil/mem.h"

#include "libavcodec/bsf.h"
#include "libavcodec/bsf_internal.h"
#include "libavcodec/cbs.h"
#include "libavcodec/itut35.h"
#include "libavcodec/sei.h"
#include "libavcodec/xiph.h"

typedef struct NotesContext {
    CodedBitstreamContext *cbc;
    CodedBitstreamFragment fragment;
} NotesContext;

enum Kept { DROP, KEEP, CHANGED };

static int is_name(const uint8_t *data, size_t size, const char *name)
{
    size_t length = strlen(name);
    return size >= length && !memcmp(data, name, length);
}

/* Captions, and the shape of the picture in television. */
static int is_caption(const uint8_t *data, size_t size)
{
    return is_name(data, size, "GA94\x03") || is_name(data, size, "DTG1");
}

static int keeps_t35(const uint8_t *data, size_t size)
{
    int provider;

    if (size < 4)
        return 0;
    provider = AV_RB16(data + 1);
    if (data[0] == ITU_T_T35_COUNTRY_CODE_CN)
        return provider == ITU_T_T35_PROVIDER_CODE_HDR_VIVID;
    if (data[0] != ITU_T_T35_COUNTRY_CODE_US)
        return 0;
    switch (provider) {
    case ITU_T_T35_PROVIDER_CODE_ATSC:
        return is_caption(data + 3, size - 3);
    case ITU_T_T35_PROVIDER_CODE_DOLBY:
    case ITU_T_T35_PROVIDER_CODE_SAMSUNG:
    case ITU_T_T35_PROVIDER_CODE_SMPTE:
    case ITU_T_T35_PROVIDER_CODE_AOM:
        return 1;
    }
    return 0;
}

static int keeps_message(unsigned type, const uint8_t *data, size_t size)
{
    switch (type) {
    case SEI_TYPE_USER_DATA_REGISTERED_ITU_T_T35:
        return keeps_t35(data, size);
    case SEI_TYPE_BUFFERING_PERIOD:
    case SEI_TYPE_PIC_TIMING:
    case SEI_TYPE_RECOVERY_POINT:
    case SEI_TYPE_FILM_GRAIN_CHARACTERISTICS:
    case SEI_TYPE_TONE_MAPPING_INFO:
    case SEI_TYPE_FRAME_PACKING_ARRANGEMENT:
    case SEI_TYPE_DISPLAY_ORIENTATION:
    case SEI_TYPE_ACTIVE_PARAMETER_SETS:
    case SEI_TYPE_DECODING_UNIT_INFO:
    case SEI_TYPE_TEMPORAL_SUB_LAYER_ZERO_IDX:
    case SEI_TYPE_DECODED_PICTURE_HASH:
    case SEI_TYPE_MASTERING_DISPLAY_COLOUR_VOLUME:
    case SEI_TYPE_KNEE_FUNCTION_INFO:
    case SEI_TYPE_COLOUR_REMAPPING_INFO:
    case SEI_TYPE_CONTENT_LIGHT_LEVEL_INFO:
    case SEI_TYPE_ALTERNATIVE_TRANSFER_CHARACTERISTICS:
    case SEI_TYPE_AMBIENT_VIEWING_ENVIRONMENT:
    case SEI_TYPE_CONTENT_COLOUR_VOLUME:
    case SEI_TYPE_EQUIRECTANGULAR_PROJECTION:
    case SEI_TYPE_CUBEMAP_PROJECTION:
    case SEI_TYPE_FISHEYE_VIDEO_INFO:
    case SEI_TYPE_SPHERE_ROTATION:
    case SEI_TYPE_REGIONWISE_PACKING:
    case SEI_TYPE_ALPHA_CHANNEL_INFO:
    case SEI_TYPE_THREE_DIMENSIONAL_REFERENCE_DISPLAYS_INFO:
        return 1;
    }
    return 0;
}

/* Writes the kept messages of one unit anew. Its header has one or two bytes. */
static int filter_messages(CodedBitstreamUnit *unit, size_t header)
{
    size_t size = unit->data_size, length = header, last, at, out = header, zeros = 0;
    uint8_t *plain, *kept;
    AVBufferRef *made;
    int drops = 0, result;

    if (size <= header)
        return DROP;
    plain = av_malloc(size);
    kept  = av_malloc(size);
    if (!plain || !kept) {
        result = AVERROR(ENOMEM);
        goto end;
    }
    memcpy(plain, unit->data, header);
    memcpy(kept,  unit->data, header);
    for (at = header; at < size; at++) {
        if (zeros >= 2 && unit->data[at] == 3) {
            zeros = 0;
            continue;
        }
        zeros = unit->data[at] ? 0 : zeros + 1;
        plain[length++] = unit->data[at];
    }
    for (last = length; last > header && !plain[last - 1]; last--);
    /* The last byte holds only the bit that ends the unit. */
    last = last > header ? last - 1 : header;
    for (at = header; at < last;) {
        size_t begin = at, count = 0;
        unsigned type = 0;

        while (at < last && plain[at] == 0xff) {
            type += 255;
            at++;
        }
        if (at < last)
            type += plain[at++];
        while (at < last && plain[at] == 0xff) {
            count += 255;
            at++;
        }
        if (at < last)
            count += plain[at++];
        else
            count = SIZE_MAX;
        if (count > last - at) {
            drops = 1;
            break;
        }
        if (keeps_message(type, plain + at, count)) {
            memcpy(kept + out, plain + begin, at + count - begin);
            out += at + count - begin;
        } else {
            drops = 1;
        }
        at += count;
    }
    if (out == header) {
        result = DROP;
        goto end;
    }
    if (!drops) {
        result = KEEP;
        goto end;
    }
    kept[out++] = 0x80;
    made = av_buffer_allocz(out + out / 2 + 1 + AV_INPUT_BUFFER_PADDING_SIZE);
    if (!made) {
        result = AVERROR(ENOMEM);
        goto end;
    }
    memcpy(made->data, kept, header);
    for (at = length = header, zeros = 0; at < out; at++) {
        if (zeros >= 2 && kept[at] <= 3) {
            made->data[length++] = 3;
            zeros = 0;
        }
        zeros = kept[at] ? 0 : zeros + 1;
        made->data[length++] = kept[at];
    }
    av_buffer_unref(&unit->data_ref);
    unit->data_ref  = made;
    unit->data      = made->data;
    unit->data_size = length;
    result = CHANGED;
end:
    av_free(plain);
    av_free(kept);
    return result;
}

static int filter_h264(CodedBitstreamUnit *unit)
{
    if (unit->type == 6)
        return filter_messages(unit, 1);
    /* Slices, parameters, borders, and the layers for a second eye or a transparent part. */
    return unit->type >= 1 && unit->type <= 11 || unit->type >= 13 && unit->type <= 15 ||
           unit->type >= 19 && unit->type <= 21;
}

static int filter_hevc(CodedBitstreamUnit *unit)
{
    if (unit->type == 39 || unit->type == 40)
        return filter_messages(unit, 2);
    /* The colors of Dolby Vision. */
    if (unit->type == 62)
        return unit->data_size > 2 && unit->data[2] == 0x19;
    return unit->type <= 9 || unit->type >= 16 && unit->type <= 21 || unit->type >= 32 && unit->type <= 37 ||
           unit->type == 63;
}

static int filter_av1(CodedBitstreamUnit *unit)
{
    const uint8_t *data = unit->data, *end = data + unit->data_size;
    int has_size, type;

    if (unit->type != 5)
        return unit->type >= 1 && unit->type <= 8;
    if (unit->data_size < 2)
        return DROP;
    has_size = data[0] & 2;
    data += data[0] & 4 ? 2 : 1;
    if (has_size) {
        while (data < end && *data & 0x80)
            data++;
        data++;
    }
    if (data >= end)
        return DROP;
    type = *data++;
    return type >= 1 && type <= 3 || type == 4 && keeps_t35(data, end - data);
}

static int filter_units(AVBSFContext *bsf, CodedBitstreamFragment *frag)
{
    for (int i = frag->nb_units - 1; i >= 0; i--) {
        CodedBitstreamUnit *unit = &frag->units[i];
        int kept = bsf->par_in->codec_id == AV_CODEC_ID_H264 ? filter_h264(unit)
                 : bsf->par_in->codec_id == AV_CODEC_ID_HEVC ? filter_hevc(unit)
                 : filter_av1(unit);
        if (kept < 0)
            return kept;
        if (kept == DROP)
            ff_cbs_delete_unit(frag, i);
    }
    return 0;
}

/* The name of an encoder tells some players how the pictures are ordered. */
static int is_encoder(const uint8_t *data, size_t size)
{
    while (size && !data[size - 1])
        size--;
    if (size > 32 || !(is_name(data, size, "DivX") || is_name(data, size, "XviD") || is_name(data, size, "Lavc")))
        return 0;
    for (size_t i = 0; i < size; i++)
        if (!(data[i] >= '0' && data[i] <= '9' || data[i] >= 'a' && data[i] <= 'z' ||
              data[i] >= 'A' && data[i] <= 'Z' || data[i] == '.'))
            return 0;
    return 1;
}

/* The older videos mark every part with three bytes that stand nowhere else. */
static size_t filter_marked(uint8_t *out, const uint8_t *in, size_t size, int has_encoder)
{
    size_t length = 0, begin = 0, at;

    for (at = 0; at <= size; at++) {
        const uint8_t *part = in + begin;
        size_t count = at - begin;
        int starts = at + 3 < size && !in[at] && !in[at + 1] && in[at + 2] == 1;

        if (at < size && (!starts || !count))
            continue;
        if (count < 4 || part[0] || part[1] || part[2] != 1 || part[3] != 0xb2 ||
            is_caption(part + 4, count - 4) || is_name(part + 4, count - 4, "CC\x01\xf8") ||
            has_encoder && is_encoder(part + 4, count - 4)) {
            memcpy(out + length, part, count);
            length += count;
        }
        begin = at;
    }
    return length;
}

static int64_t filter_png(uint8_t *out, const uint8_t *in, size_t size)
{
    static const char kept[] = "IHDR PLTE IDAT IEND tRNS gAMA cHRM sRGB iCCP sBIT bKGD pHYs cICP mDCV cLLI acTL fcTL fdAT";
    size_t length = 8;

    if (size < 8 || memcmp(in, "\x89PNG\r\n\x1a\n", 8))
        return AVERROR_INVALIDDATA;
    memcpy(out, in, 8);
    for (size_t at = 8; at < size;) {
        char name[5] = { 0 };
        size_t count;

        if (size - at < 12)
            break;
        count = (size_t)AV_RB32(in + at) + 12;
        if (count > size - at)
            return AVERROR_INVALIDDATA;
        memcpy(name, in + at + 4, 4);
        if (strlen(name) == 4 && !strchr(name, ' ') && strstr(kept, name)) {
            memcpy(out + length, in + at, count);
            length += count;
        }
        at += count;
    }
    return length;
}

/* These formats keep an own list of names beside their settings. It becomes an empty one. */
static int filter_comments(AVBSFContext *bsf)
{
    static const uint8_t vorbis[] = "\x03vorbis\0\0\0\0\0\0\0\0\x01", theora[] = "\x81theora\0\0\0\0\0\0\0\0";
    int is_vorbis = bsf->par_in->codec_id == AV_CODEC_ID_VORBIS, err, length[3];
    const uint8_t *start[3], *empty = is_vorbis ? vorbis : theora;
    size_t count = is_vorbis ? 16 : 15, at = 0;
    uint8_t *data;

    err = avpriv_split_xiph_headers(bsf->par_in->extradata, bsf->par_in->extradata_size, is_vorbis ? 30 : 42,
                                    start, length);
    if (err < 0)
        return err;
    data = av_mallocz(length[0] / 255 + 3 + length[0] + count + length[2] + AV_INPUT_BUFFER_PADDING_SIZE);
    if (!data)
        return AVERROR(ENOMEM);
    data[at++] = 2;
    at += av_xiphlacing(data + at, length[0]);
    at += av_xiphlacing(data + at, count);
    memcpy(data + at, start[0], length[0]);
    at += length[0];
    memcpy(data + at, empty, count);
    at += count;
    memcpy(data + at, start[2], length[2]);
    at += length[2];
    av_freep(&bsf->par_out->extradata);
    bsf->par_out->extradata      = data;
    bsf->par_out->extradata_size = at;
    return 0;
}

static int notes_filter(AVBSFContext *bsf, AVPacket *pkt)
{
    NotesContext *ctx = bsf->priv_data;
    int err = ff_bsf_get_packet_ref(bsf, pkt);

    if (err < 0)
        return err;
    /* Only the settings of H.264 cannot hold notes, so others must not change in the middle. */
    if (bsf->par_in->codec_id != AV_CODEC_ID_H264 && av_packet_get_side_data(pkt, AV_PKT_DATA_NEW_EXTRADATA, NULL)) {
        av_packet_unref(pkt);
        return AVERROR_PATCHWELCOME;
    }
    switch (bsf->par_in->codec_id) {
    case AV_CODEC_ID_H264:
    case AV_CODEC_ID_HEVC:
    case AV_CODEC_ID_AV1:
        err = ff_cbs_read_packet(ctx->cbc, &ctx->fragment, pkt);
        if (err >= 0)
            err = filter_units(bsf, &ctx->fragment);
        if (err >= 0)
            err = ctx->fragment.nb_units ? ff_cbs_write_packet(ctx->cbc, pkt, &ctx->fragment) : AVERROR(EAGAIN);
        ff_cbs_fragment_reset(&ctx->fragment);
        break;
    case AV_CODEC_ID_MPEG1VIDEO:
    case AV_CODEC_ID_MPEG2VIDEO:
    case AV_CODEC_ID_MPEG4:
    case AV_CODEC_ID_PNG:
    case AV_CODEC_ID_APNG: {
        AVBufferRef *made = av_buffer_allocz(pkt->size + AV_INPUT_BUFFER_PADDING_SIZE);
        int64_t length;

        if (!made) {
            err = AVERROR(ENOMEM);
            break;
        }
        length = bsf->par_in->codec_id == AV_CODEC_ID_PNG || bsf->par_in->codec_id == AV_CODEC_ID_APNG
                 ? filter_png(made->data, pkt->data, pkt->size)
                 : filter_marked(made->data, pkt->data, pkt->size, bsf->par_in->codec_id == AV_CODEC_ID_MPEG4);
        if (length < 0) {
            av_buffer_unref(&made);
            err = length;
            break;
        }
        av_buffer_unref(&pkt->buf);
        pkt->buf  = made;
        pkt->data = made->data;
        pkt->size = length;
        break;
    }
    }
    if (err < 0)
        av_packet_unref(pkt);
    return err;
}

static int notes_init(AVBSFContext *bsf)
{
    static const CodedBitstreamUnitType none = 0;
    NotesContext *ctx = bsf->priv_data;
    int err = 0;

    switch (bsf->par_in->codec_id) {
    case AV_CODEC_ID_H264:
    case AV_CODEC_ID_HEVC:
    case AV_CODEC_ID_AV1:
        err = ff_cbs_init(&ctx->cbc, bsf->par_in->codec_id, bsf);
        if (err < 0)
            return err;
        /* Nothing is taken apart. Only the borders of the units are found. */
        ctx->cbc->decompose_unit_types    = &none;
        ctx->cbc->nb_decompose_unit_types = 0;
        if (!bsf->par_in->extradata_size)
            return 0;
        err = ff_cbs_read_extradata(ctx->cbc, &ctx->fragment, bsf->par_in);
        if (err >= 0)
            err = filter_units(bsf, &ctx->fragment);
        if (err >= 0)
            err = ff_cbs_write_extradata(ctx->cbc, bsf->par_out, &ctx->fragment);
        ff_cbs_fragment_reset(&ctx->fragment);
        return err;
    case AV_CODEC_ID_MPEG1VIDEO:
    case AV_CODEC_ID_MPEG2VIDEO:
    case AV_CODEC_ID_MPEG4:
        if (bsf->par_in->extradata_size)
            bsf->par_out->extradata_size =
                filter_marked(bsf->par_out->extradata, bsf->par_in->extradata, bsf->par_in->extradata_size,
                              bsf->par_in->codec_id == AV_CODEC_ID_MPEG4);
        return 0;
    case AV_CODEC_ID_VORBIS:
    case AV_CODEC_ID_THEORA:
        return filter_comments(bsf);
    }
    return 0;
}

static void notes_close(AVBSFContext *bsf)
{
    NotesContext *ctx = bsf->priv_data;

    ff_cbs_fragment_free(&ctx->fragment);
    ff_cbs_close(&ctx->cbc);
}

static void notes_flush(AVBSFContext *bsf)
{
    NotesContext *ctx = bsf->priv_data;

    ff_cbs_fragment_reset(&ctx->fragment);
    if (ctx->cbc)
        ff_cbs_flush(ctx->cbc);
}

const FFBitStreamFilter ff_notes_bsf = {
    .p.name         = "notes",
    .priv_data_size = sizeof(NotesContext),
    .init           = &notes_init,
    .flush          = &notes_flush,
    .close          = &notes_close,
    .filter         = &notes_filter,
};
