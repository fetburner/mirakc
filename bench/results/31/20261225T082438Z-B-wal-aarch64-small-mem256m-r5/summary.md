# B-wal (aarch64-small-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T08:24:38+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2957312 | 2957312 | 2957312 | 1 |
| idle | cgroup_current | bytes | 159178752 | 159178752 | 159178752 | 1 |
| idle | pss | bytes | 104526848 | 104526848 | 104526848 | 1 |
| idle | rss | bytes | 106266624 | 106266624 | 106266624 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.442 | 0.442 | 0.442 | 1 |
| program_by_id | latency p50 | ms | 0.301 | 0.301 | 0.301 | 1 |
| program_by_id | latency p95 | ms | 0.342 | 0.342 | 0.342 | 1 |
| program_by_id | latency p99 | ms | 0.384 | 0.384 | 0.384 | 1 |
| program_by_id | logical_write_bytes | bytes | 1364069 | 1364069 | 1364069 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3050.21 | 3050.21 | 3050.21 | 1 |
| programs_all | cpu_ms | ms | 59770 | 59770 | 59770 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 71.192 | 71.192 | 71.192 | 1 |
| programs_all | latency p50 | ms | 56.782 | 56.782 | 56.782 | 1 |
| programs_all | latency p95 | ms | 63.189 | 63.189 | 63.189 | 1 |
| programs_all | latency p99 | ms | 66.352 | 66.352 | 66.352 | 1 |
| programs_all | logical_write_bytes | bytes | 20531735016 | 20531735016 | 20531735016 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.521 | 17.521 | 17.521 | 1 |
| programs_by_service | cpu_ms | ms | 860 | 860 | 860 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.344 | 1.344 | 1.344 | 1 |
| programs_by_service | latency p50 | ms | 1.056 | 1.056 | 1.056 | 1 |
| programs_by_service | latency p95 | ms | 1.214 | 1.214 | 1.214 | 1 |
| programs_by_service | latency p99 | ms | 1.275 | 1.275 | 1.275 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311031053 | 311031053 | 311031053 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 909.428 | 909.428 | 909.428 | 1 |
| record_by_id | cpu_ms | ms | 250 | 250 | 250 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.691 | 0.691 | 0.691 | 1 |
| record_by_id | latency p50 | ms | 0.45 | 0.45 | 0.45 | 1 |
| record_by_id | latency p95 | ms | 0.553 | 0.553 | 0.553 | 1 |
| record_by_id | latency p99 | ms | 0.597 | 0.597 | 0.597 | 1 |
| record_by_id | logical_write_bytes | bytes | 1483919 | 1483919 | 1483919 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2052.98 | 2052.98 | 2052.98 | 1 |
| records_list | cpu_ms | ms | 1260 | 1260 | 1260 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.282 | 2.282 | 2.282 | 1 |
| records_list | latency p50 | ms | 1.492 | 1.492 | 1.492 | 1 |
| records_list | latency p95 | ms | 1.59 | 1.59 | 1.59 | 1 |
| records_list | latency p99 | ms | 1.642 | 1.642 | 1.642 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 663.307 | 663.307 | 663.307 | 1 |
| schedule_add | cpu_ms | ms | 720 | 720 | 720 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 4.843 | 4.843 | 4.843 | 1 |
| schedule_add | latency p50 | ms | 1.355 | 1.355 | 1.355 | 1 |
| schedule_add | latency p95 | ms | 1.549 | 1.549 | 1.549 | 1 |
| schedule_add | latency p99 | ms | 3.169 | 3.169 | 3.169 | 1 |
| schedule_add | logical_write_bytes | bytes | 46966133 | 46966133 | 46966133 | 1 |
| schedule_add | physical_write_bytes | bytes | 49541120 | 49541120 | 49541120 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 699.571 | 699.571 | 699.571 | 1 |
| schedule_delete | cpu_ms | ms | 660 | 660 | 660 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 4.147 | 4.147 | 4.147 | 1 |
| schedule_delete | latency p50 | ms | 1.209 | 1.209 | 1.209 | 1 |
| schedule_delete | latency p95 | ms | 1.434 | 1.434 | 1.434 | 1 |
| schedule_delete | latency p99 | ms | 2.123 | 2.123 | 2.123 | 1 |
| schedule_delete | logical_write_bytes | bytes | 40024172 | 40024172 | 40024172 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44339200 | 44339200 | 44339200 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 780.766 | 780.766 | 780.766 | 1 |
| schedules_list | cpu_ms | ms | 160 | 160 | 160 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.585 | 0.585 | 0.585 | 1 |
| schedules_list | latency p50 | ms | 0.361 | 0.361 | 0.361 | 1 |
| schedules_list | latency p95 | ms | 0.412 | 0.412 | 0.412 | 1 |
| schedules_list | latency p99 | ms | 0.455 | 0.455 | 0.455 | 1 |
| schedules_list | logical_write_bytes | bytes | 14321000 | 14321000 | 14321000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2575.139 | 2575.139 | 2575.139 | 1 |
| startup | data_ready max | ms | 543.892 | 543.892 | 543.892 | 1 |
| startup | data_ready p50 | ms | 525.352 | 525.352 | 525.352 | 1 |
| startup | http_ready max | ms | 82.405 | 82.405 | 82.405 | 1 |
| startup | http_ready p50 | ms | 79.296 | 79.296 | 79.296 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 320 | 320 | 320 | 1 |
| whole_run | cpu_ms | ms | 70780 | 70780 | 70780 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 230019072 | 230019072 | 230019072 | 1 |
