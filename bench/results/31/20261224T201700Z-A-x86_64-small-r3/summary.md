# A (x86_64-small-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T20:17:00+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 17767 | 17767 | 17767 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 162041856 | 162041856 | 162041856 | 1 |
| idle | pss | bytes | 106776576 | 106776576 | 106776576 | 1 |
| idle | rss | bytes | 109268992 | 109268992 | 109268992 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.27 | 0.27 | 0.27 | 1 |
| program_by_id | latency p50 | ms | 0.105 | 0.105 | 0.105 | 1 |
| program_by_id | latency p95 | ms | 0.142 | 0.142 | 0.142 | 1 |
| program_by_id | latency p99 | ms | 0.165 | 0.165 | 0.165 | 1 |
| program_by_id | logical_write_bytes | bytes | 1391074 | 1391074 | 1391074 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8299.345 | 8299.345 | 8299.345 | 1 |
| programs_all | cpu_ms | ms | 49060 | 49060 | 49060 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 64.784 | 64.784 | 64.784 | 1 |
| programs_all | latency p50 | ms | 49.152 | 49.152 | 49.152 | 1 |
| programs_all | latency p95 | ms | 58.956 | 58.956 | 58.956 | 1 |
| programs_all | latency p99 | ms | 61.408 | 61.408 | 61.408 | 1 |
| programs_all | logical_write_bytes | bytes | 20531872408 | 20531872408 | 20531872408 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.931 | 19.931 | 19.931 | 1 |
| programs_by_service | cpu_ms | ms | 610 | 610 | 610 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.924 | 2.924 | 2.924 | 1 |
| programs_by_service | latency p50 | ms | 0.747 | 0.747 | 0.747 | 1 |
| programs_by_service | latency p95 | ms | 0.832 | 0.832 | 0.832 | 1 |
| programs_by_service | latency p99 | ms | 0.884 | 0.884 | 0.884 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310885208 | 310885208 | 310885208 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1312.326 | 1312.326 | 1312.326 | 1 |
| record_by_id | cpu_ms | ms | 80 | 80 | 80 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.369 | 0.369 | 0.369 | 1 |
| record_by_id | latency p50 | ms | 0.15 | 0.15 | 0.15 | 1 |
| record_by_id | latency p95 | ms | 0.199 | 0.199 | 0.199 | 1 |
| record_by_id | latency p99 | ms | 0.237 | 0.237 | 0.237 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480271 | 1480271 | 1480271 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 6154.917 | 6154.917 | 6154.917 | 1 |
| records_list | cpu_ms | ms | 4450 | 4450 | 4450 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 5.096 | 5.096 | 5.096 | 1 |
| records_list | latency p50 | ms | 3.997 | 3.997 | 3.997 | 1 |
| records_list | latency p95 | ms | 4.512 | 4.512 | 4.512 | 1 |
| records_list | latency p99 | ms | 4.59 | 4.59 | 4.59 | 1 |
| records_list | logical_write_bytes | bytes | 129045744 | 129045744 | 129045744 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 250.846 | 250.846 | 250.846 | 1 |
| schedule_add | cpu_ms | ms | 1400 | 1400 | 1400 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.519 | 8.519 | 8.519 | 1 |
| schedule_add | latency p50 | ms | 1.792 | 1.792 | 1.792 | 1 |
| schedule_add | latency p95 | ms | 7.906 | 7.906 | 7.906 | 1 |
| schedule_add | latency p99 | ms | 8.192 | 8.192 | 8.192 | 1 |
| schedule_add | logical_write_bytes | bytes | 1007355695 | 1007355695 | 1007355695 | 1 |
| schedule_add | physical_write_bytes | bytes | 1007890432 | 1007890432 | 1007890432 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 284.442 | 284.442 | 284.442 | 1 |
| schedule_delete | cpu_ms | ms | 1370 | 1370 | 1370 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 6.995 | 6.995 | 6.995 | 1 |
| schedule_delete | latency p50 | ms | 2.922 | 2.922 | 2.922 | 1 |
| schedule_delete | latency p95 | ms | 6.393 | 6.393 | 6.393 | 1 |
| schedule_delete | latency p99 | ms | 6.723 | 6.723 | 6.723 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1014770249 | 1014770249 | 1014770249 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1016901632 | 1016901632 | 1016901632 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 293.946 | 293.946 | 293.946 | 1 |
| schedules_list | cpu_ms | ms | 70 | 70 | 70 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.698 | 0.698 | 0.698 | 1 |
| schedules_list | latency p50 | ms | 0.146 | 0.146 | 0.146 | 1 |
| schedules_list | latency p95 | ms | 0.192 | 0.192 | 0.192 | 1 |
| schedules_list | latency p99 | ms | 0.208 | 0.208 | 0.208 | 1 |
| schedules_list | logical_write_bytes | bytes | 15172000 | 15172000 | 15172000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6051.675 | 6051.675 | 6051.675 | 1 |
| startup | data_ready max | ms | 431.967 | 431.967 | 431.967 | 1 |
| startup | data_ready p50 | ms | 430.048 | 430.048 | 430.048 | 1 |
| startup | http_ready max | ms | 63.487 | 63.487 | 63.487 | 1 |
| startup | http_ready p50 | ms | 56.762 | 56.762 | 56.762 | 1 |
| whole_run | cgroup_peak | bytes | 253501440 | 253501440 | 253501440 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 180 | 180 | 180 | 1 |
| whole_run | cpu_ms | ms | 63270 | 63270 | 63270 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 195272704 | 195272704 | 195272704 | 1 |
