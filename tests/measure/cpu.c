#include <libproc.h>
#include <mach/mach_time.h>
#include <stdio.h>
#include <stdlib.h>
int main(int c,char**v){mach_timebase_info_data_t t;mach_timebase_info(&t);double s=0;for(int i=1;i<c;i++){struct rusage_info_v4 r;if(!proc_pid_rusage(atoi(v[i]),RUSAGE_INFO_V4,(rusage_info_t*)&r)){double x=(double)(r.ri_user_time+r.ri_system_time)*t.numer/t.denom/1e6;printf("%.3f ",x);s+=x;}}printf("%.3f\n",s);}
