#!/bin/zsh
# Builds the parts of File Converter from the copies in vendor/converter: FFmpeg without anything under the
# GPL, with the codecs of MP3, WebM, Ogg and WebP. The PDF part of Chrome is a ready-made package. Nothing is
# loaded from the internet.
# Use: tools/converter.sh <arm64|x86_64> <folder for the results>
set -e
arch=$1
out=$(mkdir -p $2 && cd $2 && pwd)
from=${0:A:h}/../vendor/converter
work=$(mktemp -d)
trap "rm -rf $work" EXIT
export MACOSX_DEPLOYMENT_TARGET=14.0
flags="-arch $arch -O2 -mmacosx-version-min=14.0"
jobs=$(sysctl -n hw.ncpu)
own=$work/own
# Every archive has to be the one whose checksum stands in checks/parts.json, also the ready-made one of PDFium.
for archive in $from/*; do
  sum=$(shasum -a 256 $archive | cut -d ' ' -f 1)
  grep -q "\"vendor/converter/${archive:t}\": \"$sum\"" $from/../../checks/parts.json || { echo "${archive:t} has another checksum"; exit 1 }
done
unpack() { mkdir -p $work/$1 && tar -xf $from/$2 -C $work/$1 --strip-components=1 }
library() { (cd $work/$1 && shift && CFLAGS=$flags LDFLAGS="-arch $arch" ./configure --host=${arch/arm64/aarch64}-apple-darwin --prefix=$own --disable-shared --enable-static --disable-dependency-tracking "$@" > log 2>&1 && make -j$jobs >> log 2>&1 && make install >> log 2>&1) || { tail -40 $work/$1/log; exit 1 } }

unpack ogg libogg-1.3.6.tar.xz
library ogg
unpack vorbis libvorbis-1.3.7.tar.xz
# This old option of its script is unknown to the newer compilers of Apple.
sed -i '' 's/-force_cpusubtype_ALL//g' $work/vorbis/configure
library vorbis --with-ogg=$own --disable-docs --disable-examples --disable-oggtest
unpack lame lame-4.1.tar.gz
library lame --disable-frontend --disable-decoder --disable-gtktest
unpack webp libwebp-1.6.0.tar.gz
mkdir -p $own/include/webp $own/lib/pkgconfig
(cd $work/webp && make -f makefile.unix -j$jobs CC="clang $flags" EXTRA_FLAGS="" EXTRA_LIBS="" src/libwebp.a src/mux/libwebpmux.a sharpyuv/libsharpyuv.a > log 2>&1) || { tail -40 $work/webp/log; exit 1 }
cp $work/webp/src/libwebp.a $work/webp/src/mux/libwebpmux.a $work/webp/sharpyuv/libsharpyuv.a $own/lib
cp $work/webp/src/webp/*.h $own/include/webp
for name in libwebp libwebpmux; do echo "Version: 1.6.0" > $own/lib/pkgconfig/$name.pc; done
unpack vpx libvpx-1.17.0.tar.gz
# Without an assembler, the encoder for Intel is only slower.
target=$arch-darwin23-gcc
[ $arch = x86_64 ] && ! which nasm > /dev/null && target=generic-gnu
# Both programs keep the line that set them up, with the folders of this computer in it. It is left out.
(cd $work/vpx && CC="clang -arch $arch" CXX="clang++ -arch $arch" ./configure --target=$target --prefix=$own --disable-examples --disable-tools --disable-docs --disable-unit-tests --disable-vp8 --enable-vp9 --disable-vp9-decoder --enable-vp9-highbitdepth --enable-pic --disable-debug --enable-runtime-cpu-detect --extra-cflags="-mmacosx-version-min=14.0" > log 2>&1 && sed -i '' 's/cfg = ".*"/cfg = ""/' vpx_config.c && make -j$jobs >> log 2>&1 && make install >> log 2>&1) || { tail -40 $work/vpx/log; exit 1 }

# A stand-in for the program pkg-config, which this computer need not have.
cat > $work/pkg-config <<P
#!/bin/zsh
export PKG_CONFIG_PATH=$own/lib/pkgconfig
name=\${@[-1]%% *}
case "\$*" in
  *--version*) echo 0.29 ;;
  *--exists*) [ -f $own/lib/pkgconfig/\$name.pc ] ;;
  *--cflags*) echo -I$own/include ;;
  *--libs*) case \$name in
    vpx) echo -L$own/lib -lvpx -lm ;;
    vorbisenc) echo -L$own/lib -lvorbisenc -lvorbis -logg -lm ;;
    vorbis) echo -L$own/lib -lvorbis -logg -lm ;;
    ogg) echo -L$own/lib -logg ;;
    libwebpmux) echo -L$own/lib -lwebpmux -lwebp -lsharpyuv -lm ;;
    libwebp) echo -L$own/lib -lwebp -lsharpyuv -lm ;;
  esac ;;
  *--modversion*) sed -n 's/^Version: *//p' $own/lib/pkgconfig/\$name.pc ;;
esac
P
chmod +x $work/pkg-config

list() { print -r -- ${(j:,:)@} }
unpack ffmpeg ffmpeg-9.1.tar.xz
# Our own filter for the notes inside of copied videos.
cp ${0:A:h}/notes.c $work/ffmpeg/libavcodec/bsf
echo 'OBJS-$(CONFIG_NOTES_BSF) += bsf/notes.o' >> $work/ffmpeg/libavcodec/bsf/Makefile
sed -i '' 's/^extern const FFBitStreamFilter ff_null_bsf;/extern const FFBitStreamFilter ff_notes_bsf;\n&/' $work/ffmpeg/libavcodec/bitstream_filters.c
sed -i '' 's/^filter_units_bsf_select=.*/&\nnotes_bsf_select="cbs_h264 cbs_h265 cbs_av1"/' $work/ffmpeg/configure
(cd $work/ffmpeg && ./configure --arch=$arch --target-os=darwin --enable-cross-compile --cc=clang --extra-cflags="$flags -I$own/include" --extra-ldflags="-arch $arch -mmacosx-version-min=14.0 -L$own/lib" \
  --pkg-config=$work/pkg-config --pkg-config-flags=--static --disable-everything --disable-autodetect --disable-network --disable-doc --disable-debug --disable-ffplay --disable-ffprobe --disable-avdevice \
  $([ $arch = x86_64 ] && ! which nasm > /dev/null && echo --disable-x86asm) \
  --enable-ffmpeg --enable-zlib --enable-libmp3lame --enable-libvpx --enable-libvorbis --enable-libwebp --enable-videotoolbox --enable-audiotoolbox \
  --enable-protocol=$(list fd pipe) \
  --enable-demuxer=$(list aac avi flac gif matroska mov mp3 ogg rawvideo wav w64) \
  --enable-muxer=$(list adts flac gif ipod matroska mp3 mp4 null ogg rawvideo wav webm webp) \
  --enable-decoder=$(list aac ac3 adpcm_ima_qt adpcm_ima_wav adpcm_ms alac amrnb amrwb cinepak dca dnxhd dvvideo eac3 ffv1 flac flv gif h263 h264 hevc huffyuv mjpeg mp1 mp2 mp3 mpeg1video mpeg2video mpeg4 msmpeg4v1 msmpeg4v2 msmpeg4v3 opus pcm_alaw pcm_f32le pcm_f64le pcm_mulaw pcm_s16be pcm_s16le pcm_s24be pcm_s24le pcm_s32le pcm_u8 png prores qtrle rawvideo theora vorbis vp8 vp9 wmav1 wmav2 wmv1 wmv2 wmv3) \
  --enable-encoder=$(list aac_at flac gif h264_videotoolbox libmp3lame libvorbis libvpx_vp9 libwebp libwebp_anim mjpeg pcm_f32le pcm_s16le pcm_s24le rawvideo) \
  --enable-parser=$(list aac ac3 flac gif h263 h264 hevc mjpeg mpegaudio mpeg4video mpegvideo opus png vorbis vp8 vp9) \
  --enable-bsf=$(list aac_adtstoasc extract_extradata h264_mp4toannexb hevc_mp4toannexb notes null vp9_superframe) \
  --enable-filter=$(list aformat anull aresample color crop format fps hflip null overlay pad palettegen paletteuse rotate scale setsar split transpose vflip) \
  > log 2>&1 && sed -i '' 's/^#define FFMPEG_CONFIGURATION .*/#define FFMPEG_CONFIGURATION ""/' config.h && make -j$jobs >> log 2>&1) || { tail -40 $work/ffmpeg/log $work/ffmpeg/ffbuild/config.log; exit 1 }
# The part of libvorbis that reads files has known holes. It must not be in the program (checks/allowed.json).
nm $work/ffmpeg/ffmpeg > $work/names
grep -q " _vorbis_analysis$" $work/names || { echo "FFmpeg shows no names"; exit 1 }
grep -E " _(ov_(bitrate|clear|comment|crosslap|fopen|halfrate|info|open|pcm|raw|read|seekable|serialnumber|streams|test|time)[a-z_]*|_ov_getlap)$" $work/names && { echo "vorbisfile is in FFmpeg"; exit 1 }
grep -q "License: LGPL version 2.1 or later" $work/ffmpeg/log || { echo "FFmpeg has a wrong license"; exit 1 }
strip -x -o $out/ffmpeg $work/ffmpeg/ffmpeg
grep -qaE "${work:t}|$HOME" $out/ffmpeg && { echo "FFmpeg names a folder of this computer"; exit 1 }
mkdir -p $work/pdf && tar -xf $from/pdfium-mac-univ.tgz -C $work/pdf
lipo -thin $arch -output $out/libpdfium.dylib $work/pdf/lib/libpdfium.dylib
ls -l $out
