# B-delete (x86_64-small-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:46:08+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2945024 | 2945024 | 2945024 | 1 |
| idle | cgroup_current | bytes | 170610688 | 170610688 | 170610688 | 1 |
| idle | pss | bytes | 115389440 | 115389440 | 115389440 | 1 |
| idle | rss | bytes | 117993472 | 117993472 | 117993472 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.261 | 0.261 | 0.261 | 1 |
| program_by_id | latency p50 | ms | 0.118 | 0.118 | 0.118 | 1 |
| program_by_id | latency p95 | ms | 0.145 | 0.145 | 0.145 | 1 |
| program_by_id | latency p99 | ms | 0.161 | 0.161 | 0.161 | 1 |
| program_by_id | logical_write_bytes | bytes | 1373914 | 1373914 | 1373914 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 7702.319 | 7702.319 | 7702.319 | 1 |
| programs_all | cpu_ms | ms | 45470 | 45470 | 45470 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 65.273 | 65.273 | 65.273 | 1 |
| programs_all | latency p50 | ms | 45.36 | 45.36 | 45.36 | 1 |
| programs_all | latency p95 | ms | 54.284 | 54.284 | 54.284 | 1 |
| programs_all | latency p99 | ms | 58.557 | 58.557 | 58.557 | 1 |
| programs_all | logical_write_bytes | bytes | 20531863480 | 20531863480 | 20531863480 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 21.713 | 21.713 | 21.713 | 1 |
| programs_by_service | cpu_ms | ms | 630 | 630 | 630 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.082 | 1.082 | 1.082 | 1 |
| programs_by_service | latency p50 | ms | 0.775 | 0.775 | 0.775 | 1 |
| programs_by_service | latency p95 | ms | 0.907 | 0.907 | 0.907 | 1 |
| programs_by_service | latency p99 | ms | 0.959 | 0.959 | 0.959 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310915463 | 310915463 | 310915463 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1239.947 | 1239.947 | 1239.947 | 1 |
| record_by_id | cpu_ms | ms | 150 | 150 | 150 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.407 | 0.407 | 0.407 | 1 |
| record_by_id | latency p50 | ms | 0.251 | 0.251 | 0.251 | 1 |
| record_by_id | latency p95 | ms | 0.329 | 0.329 | 0.329 | 1 |
| record_by_id | latency p99 | ms | 0.358 | 0.358 | 0.358 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484577 | 1484577 | 1484577 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3727.613 | 3727.613 | 3727.613 | 1 |
| records_list | cpu_ms | ms | 880 | 880 | 880 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.991 | 1.991 | 1.991 | 1 |
| records_list | latency p50 | ms | 1.025 | 1.025 | 1.025 | 1 |
| records_list | latency p95 | ms | 1.074 | 1.074 | 1.074 | 1 |
| records_list | latency p99 | ms | 1.128 | 1.128 | 1.128 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 955.776 | 955.776 | 955.776 | 1 |
| schedule_add | cpu_ms | ms | 530 | 530 | 530 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 7.552 | 7.552 | 7.552 | 1 |
| schedule_add | latency p50 | ms | 1.647 | 1.647 | 1.647 | 1 |
| schedule_add | latency p95 | ms | 1.905 | 1.905 | 1.905 | 1 |
| schedule_add | latency p99 | ms | 3.396 | 3.396 | 3.396 | 1 |
| schedule_add | logical_write_bytes | bytes | 76603685 | 76603685 | 76603685 | 1 |
| schedule_add | physical_write_bytes | bytes | 85356544 | 85356544 | 85356544 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 579.203 | 579.203 | 579.203 | 1 |
| schedule_delete | cpu_ms | ms | 510 | 510 | 510 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 12.78 | 12.78 | 12.78 | 1 |
| schedule_delete | latency p50 | ms | 1.563 | 1.563 | 1.563 | 1 |
| schedule_delete | latency p95 | ms | 1.82 | 1.82 | 1.82 | 1 |
| schedule_delete | latency p99 | ms | 3.555 | 3.555 | 3.555 | 1 |
| schedule_delete | logical_write_bytes | bytes | 70651044 | 70651044 | 70651044 | 1 |
| schedule_delete | physical_write_bytes | bytes | 81154048 | 81154048 | 81154048 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 604.359 | 604.359 | 604.359 | 1 |
| schedules_list | cpu_ms | ms | 90 | 90 | 90 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.388 | 0.388 | 0.388 | 1 |
| schedules_list | latency p50 | ms | 0.207 | 0.207 | 0.207 | 1 |
| schedules_list | latency p95 | ms | 0.26 | 0.26 | 0.26 | 1 |
| schedules_list | latency p99 | ms | 0.284 | 0.284 | 0.284 | 1 |
| schedules_list | logical_write_bytes | bytes | 13782000 | 13782000 | 13782000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 4871.992 | 4871.992 | 4871.992 | 1 |
| startup | data_ready max | ms | 1859.05 | 1859.05 | 1859.05 | 1 |
| startup | data_ready p50 | ms | 1013.301 | 1013.301 | 1013.301 | 1 |
| startup | http_ready max | ms | 1106.405 | 1106.405 | 1106.405 | 1 |
| startup | http_ready p50 | ms | 256.081 | 256.081 | 256.081 | 1 |
| whole_run | cgroup_peak | bytes | 259768320 | 259768320 | 259768320 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 210 | 210 | 210 | 1 |
| whole_run | cpu_ms | ms | 53860 | 53860 | 53860 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 201646080 | 201646080 | 201646080 | 1 |
