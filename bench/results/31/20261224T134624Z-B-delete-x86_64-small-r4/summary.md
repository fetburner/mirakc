# B-delete (x86_64-small-r4)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T13:46:24+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 3006464 | 3006464 | 3006464 | 1 |
| idle | cgroup_current | bytes | 166473728 | 166473728 | 166473728 | 1 |
| idle | pss | bytes | 111340544 | 111340544 | 111340544 | 1 |
| idle | rss | bytes | 113893376 | 113893376 | 113893376 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.221 | 0.221 | 0.221 | 1 |
| program_by_id | latency p50 | ms | 0.109 | 0.109 | 0.109 | 1 |
| program_by_id | latency p95 | ms | 0.132 | 0.132 | 0.132 | 1 |
| program_by_id | latency p99 | ms | 0.147 | 0.147 | 0.147 | 1 |
| program_by_id | logical_write_bytes | bytes | 1380033 | 1380033 | 1380033 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8320.194 | 8320.194 | 8320.194 | 1 |
| programs_all | cpu_ms | ms | 53170 | 53170 | 53170 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 67.244 | 67.244 | 67.244 | 1 |
| programs_all | latency p50 | ms | 51.837 | 51.837 | 51.837 | 1 |
| programs_all | latency p95 | ms | 61.838 | 61.838 | 61.838 | 1 |
| programs_all | latency p99 | ms | 63.779 | 63.779 | 63.779 | 1 |
| programs_all | logical_write_bytes | bytes | 20531872792 | 20531872792 | 20531872792 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.443 | 18.443 | 18.443 | 1 |
| programs_by_service | cpu_ms | ms | 640 | 640 | 640 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.576 | 2.576 | 2.576 | 1 |
| programs_by_service | latency p50 | ms | 0.735 | 0.735 | 0.735 | 1 |
| programs_by_service | latency p95 | ms | 0.835 | 0.835 | 0.835 | 1 |
| programs_by_service | latency p99 | ms | 0.866 | 0.866 | 0.866 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310890651 | 310890651 | 310890651 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1320.942 | 1320.942 | 1320.942 | 1 |
| record_by_id | cpu_ms | ms | 120 | 120 | 120 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.344 | 0.344 | 0.344 | 1 |
| record_by_id | latency p50 | ms | 0.202 | 0.202 | 0.202 | 1 |
| record_by_id | latency p95 | ms | 0.236 | 0.236 | 0.236 | 1 |
| record_by_id | latency p99 | ms | 0.247 | 0.247 | 0.247 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484667 | 1484667 | 1484667 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 4623.884 | 4623.884 | 4623.884 | 1 |
| records_list | cpu_ms | ms | 820 | 820 | 820 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.11 | 1.11 | 1.11 | 1 |
| records_list | latency p50 | ms | 0.939 | 0.939 | 0.939 | 1 |
| records_list | latency p95 | ms | 1.033 | 1.033 | 1.033 | 1 |
| records_list | latency p99 | ms | 1.045 | 1.045 | 1.045 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1038.033 | 1038.033 | 1038.033 | 1 |
| schedule_add | cpu_ms | ms | 530 | 530 | 530 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 2.612 | 2.612 | 2.612 | 1 |
| schedule_add | latency p50 | ms | 1.091 | 1.091 | 1.091 | 1 |
| schedule_add | latency p95 | ms | 1.269 | 1.269 | 1.269 | 1 |
| schedule_add | latency p99 | ms | 1.328 | 1.328 | 1.328 | 1 |
| schedule_add | logical_write_bytes | bytes | 76426528 | 76426528 | 76426528 | 1 |
| schedule_add | physical_write_bytes | bytes | 85123072 | 85123072 | 85123072 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 895.879 | 895.879 | 895.879 | 1 |
| schedule_delete | cpu_ms | ms | 460 | 460 | 460 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 1.723 | 1.723 | 1.723 | 1 |
| schedule_delete | latency p50 | ms | 0.834 | 0.834 | 0.834 | 1 |
| schedule_delete | latency p95 | ms | 0.948 | 0.948 | 0.948 | 1 |
| schedule_delete | latency p99 | ms | 0.996 | 0.996 | 0.996 | 1 |
| schedule_delete | logical_write_bytes | bytes | 70506572 | 70506572 | 70506572 | 1 |
| schedule_delete | physical_write_bytes | bytes | 80994304 | 80994304 | 80994304 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1165.501 | 1165.501 | 1165.501 | 1 |
| schedules_list | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.277 | 0.277 | 0.277 | 1 |
| schedules_list | latency p50 | ms | 0.134 | 0.134 | 0.134 | 1 |
| schedules_list | latency p95 | ms | 0.158 | 0.158 | 0.158 | 1 |
| schedules_list | latency p99 | ms | 0.17 | 0.17 | 0.17 | 1 |
| schedules_list | logical_write_bytes | bytes | 15654000 | 15654000 | 15654000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6903.778 | 6903.778 | 6903.778 | 1 |
| startup | data_ready max | ms | 433.745 | 433.745 | 433.745 | 1 |
| startup | data_ready p50 | ms | 425.341 | 425.341 | 425.341 | 1 |
| startup | http_ready max | ms | 74.01 | 74.01 | 74.01 | 1 |
| startup | http_ready p50 | ms | 64.355 | 64.355 | 64.355 | 1 |
| whole_run | cgroup_peak | bytes | 266633216 | 266633216 | 266633216 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 190 | 190 | 190 | 1 |
| whole_run | cpu_ms | ms | 61960 | 61960 | 61960 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 208379904 | 208379904 | 208379904 | 1 |
