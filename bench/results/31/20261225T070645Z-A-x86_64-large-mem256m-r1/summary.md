# A (x86_64-large-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T07:06:45+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1614319 | 1614319 | 1614319 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 241164288 | 241164288 | 241164288 | 1 |
| idle | pss | bytes | 114823168 | 114823168 | 114823168 | 1 |
| idle | rss | bytes | 117243904 | 117243904 | 117243904 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 3.533 | 3.533 | 3.533 | 1 |
| program_by_id | latency p50 | ms | 0.22 | 0.22 | 0.22 | 1 |
| program_by_id | latency p95 | ms | 0.245 | 0.245 | 0.245 | 1 |
| program_by_id | latency p99 | ms | 0.255 | 0.255 | 0.255 | 1 |
| program_by_id | logical_write_bytes | bytes | 1390669 | 1390669 | 1390669 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 4345.294 | 4345.294 | 4345.294 | 1 |
| programs_all | cpu_ms | ms | 56530 | 56530 | 56530 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 104.578 | 104.578 | 104.578 | 1 |
| programs_all | latency p50 | ms | 54.918 | 54.918 | 54.918 | 1 |
| programs_all | latency p95 | ms | 62.886 | 62.886 | 62.886 | 1 |
| programs_all | latency p99 | ms | 66.672 | 66.672 | 66.672 | 1 |
| programs_all | logical_write_bytes | bytes | 20531832776 | 20531832776 | 20531832776 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.789 | 17.789 | 17.789 | 1 |
| programs_by_service | cpu_ms | ms | 660 | 660 | 660 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.102 | 1.102 | 1.102 | 1 |
| programs_by_service | latency p50 | ms | 0.803 | 0.803 | 0.803 | 1 |
| programs_by_service | latency p95 | ms | 0.902 | 0.902 | 0.902 | 1 |
| programs_by_service | latency p99 | ms | 0.927 | 0.927 | 0.927 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310920840 | 310920840 | 310920840 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1220.611 | 1220.611 | 1220.611 | 1 |
| record_by_id | cpu_ms | ms | 160 | 160 | 160 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 3.322 | 3.322 | 3.322 | 1 |
| record_by_id | latency p50 | ms | 0.398 | 0.398 | 0.398 | 1 |
| record_by_id | latency p95 | ms | 0.46 | 0.46 | 0.46 | 1 |
| record_by_id | latency p99 | ms | 0.484 | 0.484 | 0.484 | 1 |
| record_by_id | logical_write_bytes | bytes | 1473406 | 1473406 | 1473406 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2506.854 | 2506.854 | 2506.854 | 1 |
| records_list | cpu_ms | ms | 545580 | 545580 | 545580 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2870.17 | 2870.17 | 2870.17 | 1 |
| records_list | latency p50 | ms | 1303.679 | 1303.679 | 1303.679 | 1 |
| records_list | latency p95 | ms | 1690.163 | 1690.163 | 1690.163 | 1 |
| records_list | latency p99 | ms | 2186.068 | 2186.068 | 2186.068 | 1 |
| records_list | logical_write_bytes | bytes | 12853821008 | 12853821008 | 12853821008 | 1 |
| records_list | physical_write_bytes | bytes | 30765056 | 30765056 | 30765056 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 0.806 | 0.806 | 0.806 | 1 |
| schedule_add | cpu_ms | ms | 3280 | 3280 | 3280 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 30.341 | 30.341 | 30.341 | 1 |
| schedule_add | latency p50 | ms | 9.85 | 9.85 | 9.85 | 1 |
| schedule_add | latency p95 | ms | 18.796 | 18.796 | 18.796 | 1 |
| schedule_add | latency p99 | ms | 19.818 | 19.818 | 19.818 | 1 |
| schedule_add | logical_write_bytes | bytes | 2603473697 | 2603473697 | 2603473697 | 1 |
| schedule_add | physical_write_bytes | bytes | 2603917312 | 2603917312 | 2603917312 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 105.45 | 105.45 | 105.45 | 1 |
| schedule_delete | cpu_ms | ms | 3430 | 3430 | 3430 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 25.527 | 25.527 | 25.527 | 1 |
| schedule_delete | latency p50 | ms | 9.837 | 9.837 | 9.837 | 1 |
| schedule_delete | latency p95 | ms | 11.98 | 11.98 | 11.98 | 1 |
| schedule_delete | latency p99 | ms | 19.786 | 19.786 | 19.786 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2769581809 | 2769581809 | 2769581809 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2771636224 | 2771636224 | 2771636224 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 108.978 | 108.978 | 108.978 | 1 |
| schedules_list | cpu_ms | ms | 2780 | 2780 | 2780 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 4.605 | 4.605 | 4.605 | 1 |
| schedules_list | latency p50 | ms | 3.047 | 3.047 | 3.047 | 1 |
| schedules_list | latency p95 | ms | 3.136 | 3.136 | 3.136 | 1 |
| schedules_list | latency p99 | ms | 3.34 | 3.34 | 3.34 | 1 |
| schedules_list | logical_write_bytes | bytes | 1295679000 | 1295679000 | 1295679000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 324.816 | 324.816 | 324.816 | 1 |
| startup | data_ready max | ms | 6755.155 | 6755.155 | 6755.155 | 1 |
| startup | data_ready p50 | ms | 4570.841 | 4570.841 | 4570.841 | 1 |
| startup | http_ready max | ms | 79.964 | 79.964 | 79.964 | 1 |
| startup | http_ready p50 | ms | 60.66 | 60.66 | 60.66 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 240 | 240 | 240 | 1 |
| whole_run | cpu_ms | ms | 676850 | 676850 | 676850 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 246681600 | 246681600 | 246681600 | 1 |
