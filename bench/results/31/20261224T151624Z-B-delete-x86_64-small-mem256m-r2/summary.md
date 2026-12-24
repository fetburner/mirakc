# B-delete (x86_64-small-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:16:24+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2961408 | 2961408 | 2961408 | 1 |
| idle | cgroup_current | bytes | 175820800 | 175820800 | 175820800 | 1 |
| idle | pss | bytes | 120538112 | 120538112 | 120538112 | 1 |
| idle | rss | bytes | 122888192 | 122888192 | 122888192 | 1 |
| program_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.486 | 0.486 | 0.486 | 1 |
| program_by_id | latency p50 | ms | 0.267 | 0.267 | 0.267 | 1 |
| program_by_id | latency p95 | ms | 0.338 | 0.338 | 0.338 | 1 |
| program_by_id | latency p99 | ms | 0.379 | 0.379 | 0.379 | 1 |
| program_by_id | logical_write_bytes | bytes | 1386649 | 1386649 | 1386649 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3346.7 | 3346.7 | 3346.7 | 1 |
| programs_all | cpu_ms | ms | 73520 | 73520 | 73520 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 117.032 | 117.032 | 117.032 | 1 |
| programs_all | latency p50 | ms | 68.159 | 68.159 | 68.159 | 1 |
| programs_all | latency p95 | ms | 88.859 | 88.859 | 88.859 | 1 |
| programs_all | latency p99 | ms | 93.81 | 93.81 | 93.81 | 1 |
| programs_all | logical_write_bytes | bytes | 20531846480 | 20531846480 | 20531846480 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 13.607 | 13.607 | 13.607 | 1 |
| programs_by_service | cpu_ms | ms | 910 | 910 | 910 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.69 | 1.69 | 1.69 | 1 |
| programs_by_service | latency p50 | ms | 1.118 | 1.118 | 1.118 | 1 |
| programs_by_service | latency p95 | ms | 1.323 | 1.323 | 1.323 | 1 |
| programs_by_service | latency p99 | ms | 1.461 | 1.461 | 1.461 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310958874 | 310958874 | 310958874 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 863.086 | 863.086 | 863.086 | 1 |
| record_by_id | cpu_ms | ms | 230 | 230 | 230 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.607 | 0.607 | 0.607 | 1 |
| record_by_id | latency p50 | ms | 0.379 | 0.379 | 0.379 | 1 |
| record_by_id | latency p95 | ms | 0.427 | 0.427 | 0.427 | 1 |
| record_by_id | latency p99 | ms | 0.491 | 0.491 | 0.491 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477189 | 1477189 | 1477189 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2477.169 | 2477.169 | 2477.169 | 1 |
| records_list | cpu_ms | ms | 1450 | 1450 | 1450 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 3.061 | 3.061 | 3.061 | 1 |
| records_list | latency p50 | ms | 1.614 | 1.614 | 1.614 | 1 |
| records_list | latency p95 | ms | 1.759 | 1.759 | 1.759 | 1 |
| records_list | latency p99 | ms | 1.955 | 1.955 | 1.955 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 604.438 | 604.438 | 604.438 | 1 |
| schedule_add | cpu_ms | ms | 760 | 760 | 760 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 4.712 | 4.712 | 4.712 | 1 |
| schedule_add | latency p50 | ms | 1.617 | 1.617 | 1.617 | 1 |
| schedule_add | latency p95 | ms | 1.925 | 1.925 | 1.925 | 1 |
| schedule_add | latency p99 | ms | 3.067 | 3.067 | 3.067 | 1 |
| schedule_add | logical_write_bytes | bytes | 76616121 | 76616121 | 76616121 | 1 |
| schedule_add | physical_write_bytes | bytes | 82649088 | 82649088 | 82649088 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 591.882 | 591.882 | 591.882 | 1 |
| schedule_delete | cpu_ms | ms | 760 | 760 | 760 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 5.188 | 5.188 | 5.188 | 1 |
| schedule_delete | latency p50 | ms | 1.516 | 1.516 | 1.516 | 1 |
| schedule_delete | latency p95 | ms | 1.84 | 1.84 | 1.84 | 1 |
| schedule_delete | latency p99 | ms | 2.949 | 2.949 | 2.949 | 1 |
| schedule_delete | logical_write_bytes | bytes | 70720204 | 70720204 | 70720204 | 1 |
| schedule_delete | physical_write_bytes | bytes | 78905344 | 78905344 | 78905344 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 625.066 | 625.066 | 625.066 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.533 | 0.533 | 0.533 | 1 |
| schedules_list | latency p50 | ms | 0.312 | 0.312 | 0.312 | 1 |
| schedules_list | latency p95 | ms | 0.389 | 0.389 | 0.389 | 1 |
| schedules_list | latency p99 | ms | 0.423 | 0.423 | 0.423 | 1 |
| schedules_list | logical_write_bytes | bytes | 13955000 | 13955000 | 13955000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2903.077 | 2903.077 | 2903.077 | 1 |
| startup | data_ready max | ms | 698.053 | 698.053 | 698.053 | 1 |
| startup | data_ready p50 | ms | 673.749 | 673.749 | 673.749 | 1 |
| startup | http_ready max | ms | 77.936 | 77.936 | 77.936 | 1 |
| startup | http_ready p50 | ms | 69.289 | 69.289 | 69.289 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 310 | 310 | 310 | 1 |
| whole_run | cpu_ms | ms | 86510 | 86510 | 86510 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 216014848 | 216014848 | 216014848 | 1 |
