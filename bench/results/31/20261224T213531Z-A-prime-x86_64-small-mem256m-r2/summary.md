# A-prime (x86_64-small-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T21:35:32+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16204 | 16204 | 16204 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 167059456 | 167059456 | 167059456 | 1 |
| idle | pss | bytes | 111463424 | 111463424 | 111463424 | 1 |
| idle | rss | bytes | 113786880 | 113786880 | 113786880 | 1 |
| program_by_id | cpu_ms | ms | 120 | 120 | 120 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.418 | 0.418 | 0.418 | 1 |
| program_by_id | latency p50 | ms | 0.296 | 0.296 | 0.296 | 1 |
| program_by_id | latency p95 | ms | 0.33 | 0.33 | 0.33 | 1 |
| program_by_id | latency p99 | ms | 0.345 | 0.345 | 0.345 | 1 |
| program_by_id | logical_write_bytes | bytes | 1383568 | 1383568 | 1383568 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3272.342 | 3272.342 | 3272.342 | 1 |
| programs_all | cpu_ms | ms | 64790 | 64790 | 64790 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 80.792 | 80.792 | 80.792 | 1 |
| programs_all | latency p50 | ms | 61.848 | 61.848 | 61.848 | 1 |
| programs_all | latency p95 | ms | 72.961 | 72.961 | 72.961 | 1 |
| programs_all | latency p99 | ms | 75.942 | 75.942 | 75.942 | 1 |
| programs_all | logical_write_bytes | bytes | 20531845104 | 20531845104 | 20531845104 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.506 | 15.506 | 15.506 | 1 |
| programs_by_service | cpu_ms | ms | 860 | 860 | 860 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.19 | 2.19 | 2.19 | 1 |
| programs_by_service | latency p50 | ms | 1.053 | 1.053 | 1.053 | 1 |
| programs_by_service | latency p95 | ms | 1.184 | 1.184 | 1.184 | 1 |
| programs_by_service | latency p99 | ms | 1.233 | 1.233 | 1.233 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310808280 | 310808280 | 310808280 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 926.929 | 926.929 | 926.929 | 1 |
| record_by_id | cpu_ms | ms | 210 | 210 | 210 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.468 | 0.468 | 0.468 | 1 |
| record_by_id | latency p50 | ms | 0.362 | 0.362 | 0.362 | 1 |
| record_by_id | latency p95 | ms | 0.398 | 0.398 | 0.398 | 1 |
| record_by_id | latency p99 | ms | 0.411 | 0.411 | 0.411 | 1 |
| record_by_id | logical_write_bytes | bytes | 1483367 | 1483367 | 1483367 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2638.747 | 2638.747 | 2638.747 | 1 |
| records_list | cpu_ms | ms | 2360 | 2360 | 2360 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 3.25 | 3.25 | 3.25 | 1 |
| records_list | latency p50 | ms | 2.524 | 2.524 | 2.524 | 1 |
| records_list | latency p95 | ms | 2.598 | 2.598 | 2.598 | 1 |
| records_list | latency p99 | ms | 2.71 | 2.71 | 2.71 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 391.599 | 391.599 | 391.599 | 1 |
| schedule_add | cpu_ms | ms | 1850 | 1850 | 1850 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 7.377 | 7.377 | 7.377 | 1 |
| schedule_add | latency p50 | ms | 2.779 | 2.779 | 2.779 | 1 |
| schedule_add | latency p95 | ms | 4.091 | 4.091 | 4.091 | 1 |
| schedule_add | latency p99 | ms | 5.661 | 5.661 | 5.661 | 1 |
| schedule_add | logical_write_bytes | bytes | 999758142 | 999758142 | 999758142 | 1 |
| schedule_add | physical_write_bytes | bytes | 1000263680 | 1000263680 | 1000263680 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 360.452 | 360.452 | 360.452 | 1 |
| schedule_delete | cpu_ms | ms | 1790 | 1790 | 1790 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 6.917 | 6.917 | 6.917 | 1 |
| schedule_delete | latency p50 | ms | 2.378 | 2.378 | 2.378 | 1 |
| schedule_delete | latency p95 | ms | 4.016 | 4.016 | 4.016 | 1 |
| schedule_delete | latency p99 | ms | 5.633 | 5.633 | 5.633 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1006436649 | 1006436649 | 1006436649 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1008517120 | 1008517120 | 1008517120 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 394.232 | 394.232 | 394.232 | 1 |
| schedules_list | cpu_ms | ms | 120 | 120 | 120 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.389 | 0.389 | 0.389 | 1 |
| schedules_list | latency p50 | ms | 0.292 | 0.292 | 0.292 | 1 |
| schedules_list | latency p95 | ms | 0.324 | 0.324 | 0.324 | 1 |
| schedules_list | latency p99 | ms | 0.35 | 0.35 | 0.35 | 1 |
| schedules_list | logical_write_bytes | bytes | 13598000 | 13598000 | 13598000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3162.715 | 3162.715 | 3162.715 | 1 |
| startup | data_ready max | ms | 723.712 | 723.712 | 723.712 | 1 |
| startup | data_ready p50 | ms | 693.213 | 693.213 | 693.213 | 1 |
| startup | http_ready max | ms | 84.241 | 84.241 | 84.241 | 1 |
| startup | http_ready p50 | ms | 77.734 | 77.734 | 77.734 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 300 | 300 | 300 | 1 |
| whole_run | cpu_ms | ms | 79800 | 79800 | 79800 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 227397632 | 227397632 | 227397632 | 1 |
