# B-wal (x86_64-small-r3)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T13:43:00+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2940928 | 2940928 | 2940928 | 1 |
| idle | cgroup_current | bytes | 171753472 | 171753472 | 171753472 | 1 |
| idle | pss | bytes | 116098048 | 116098048 | 116098048 | 1 |
| idle | rss | bytes | 118657024 | 118657024 | 118657024 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.293 | 0.293 | 0.293 | 1 |
| program_by_id | latency p50 | ms | 0.106 | 0.106 | 0.106 | 1 |
| program_by_id | latency p95 | ms | 0.139 | 0.139 | 0.139 | 1 |
| program_by_id | latency p99 | ms | 0.152 | 0.152 | 0.152 | 1 |
| program_by_id | logical_write_bytes | bytes | 1380033 | 1380033 | 1380033 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8264.203 | 8264.203 | 8264.203 | 1 |
| programs_all | cpu_ms | ms | 50560 | 50560 | 50560 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 64.2 | 64.2 | 64.2 | 1 |
| programs_all | latency p50 | ms | 50.146 | 50.146 | 50.146 | 1 |
| programs_all | latency p95 | ms | 60.518 | 60.518 | 60.518 | 1 |
| programs_all | latency p99 | ms | 62.551 | 62.551 | 62.551 | 1 |
| programs_all | logical_write_bytes | bytes | 20531873168 | 20531873168 | 20531873168 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.333 | 19.333 | 19.333 | 1 |
| programs_by_service | cpu_ms | ms | 600 | 600 | 600 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.894 | 1.894 | 1.894 | 1 |
| programs_by_service | latency p50 | ms | 0.738 | 0.738 | 0.738 | 1 |
| programs_by_service | latency p95 | ms | 0.853 | 0.853 | 0.853 | 1 |
| programs_by_service | latency p99 | ms | 0.898 | 0.898 | 0.898 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310890619 | 310890619 | 310890619 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1309.005 | 1309.005 | 1309.005 | 1 |
| record_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.373 | 0.373 | 0.373 | 1 |
| record_by_id | latency p50 | ms | 0.175 | 0.175 | 0.175 | 1 |
| record_by_id | latency p95 | ms | 0.225 | 0.225 | 0.225 | 1 |
| record_by_id | latency p99 | ms | 0.257 | 0.257 | 0.257 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484667 | 1484667 | 1484667 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5385.398 | 5385.398 | 5385.398 | 1 |
| records_list | cpu_ms | ms | 810 | 810 | 810 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.102 | 1.102 | 1.102 | 1 |
| records_list | latency p50 | ms | 0.932 | 0.932 | 0.932 | 1 |
| records_list | latency p95 | ms | 0.97 | 0.97 | 0.97 | 1 |
| records_list | latency p99 | ms | 0.998 | 0.998 | 0.998 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1057.523 | 1057.523 | 1057.523 | 1 |
| schedule_add | cpu_ms | ms | 340 | 340 | 340 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 2.221 | 2.221 | 2.221 | 1 |
| schedule_add | latency p50 | ms | 0.487 | 0.487 | 0.487 | 1 |
| schedule_add | latency p95 | ms | 0.598 | 0.598 | 0.598 | 1 |
| schedule_add | latency p99 | ms | 0.784 | 0.784 | 0.784 | 1 |
| schedule_add | logical_write_bytes | bytes | 46808184 | 46808184 | 46808184 | 1 |
| schedule_add | physical_write_bytes | bytes | 49479680 | 49479680 | 49479680 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1960.778 | 1960.778 | 1960.778 | 1 |
| schedule_delete | cpu_ms | ms | 290 | 290 | 290 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 1.783 | 1.783 | 1.783 | 1 |
| schedule_delete | latency p50 | ms | 0.429 | 0.429 | 0.429 | 1 |
| schedule_delete | latency p95 | ms | 0.538 | 0.538 | 0.538 | 1 |
| schedule_delete | latency p99 | ms | 0.685 | 0.685 | 0.685 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39690412 | 39690412 | 39690412 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44089344 | 44089344 | 44089344 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 2201.505 | 2201.505 | 2201.505 | 1 |
| schedules_list | cpu_ms | ms | 70 | 70 | 70 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.394 | 0.394 | 0.394 | 1 |
| schedules_list | latency p50 | ms | 0.145 | 0.145 | 0.145 | 1 |
| schedules_list | latency p95 | ms | 0.179 | 0.179 | 0.179 | 1 |
| schedules_list | latency p99 | ms | 0.195 | 0.195 | 0.195 | 1 |
| schedules_list | logical_write_bytes | bytes | 15654000 | 15654000 | 15654000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6257.402 | 6257.402 | 6257.402 | 1 |
| startup | data_ready max | ms | 416.134 | 416.134 | 416.134 | 1 |
| startup | data_ready p50 | ms | 406.913 | 406.913 | 406.913 | 1 |
| startup | http_ready max | ms | 64.828 | 64.828 | 64.828 | 1 |
| startup | http_ready p50 | ms | 54.005 | 54.005 | 54.005 | 1 |
| whole_run | cgroup_peak | bytes | 261189632 | 261189632 | 261189632 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 190 | 190 | 190 | 1 |
| whole_run | cpu_ms | ms | 58850 | 58850 | 58850 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 202858496 | 202858496 | 202858496 | 1 |
