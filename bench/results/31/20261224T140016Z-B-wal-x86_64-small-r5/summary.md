# B-wal (x86_64-small-r5)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:00:16+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2957312 | 2957312 | 2957312 | 1 |
| idle | cgroup_current | bytes | 172920832 | 172920832 | 172920832 | 1 |
| idle | pss | bytes | 117233664 | 117233664 | 117233664 | 1 |
| idle | rss | bytes | 119713792 | 119713792 | 119713792 | 1 |
| program_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.482 | 0.482 | 0.482 | 1 |
| program_by_id | latency p50 | ms | 0.264 | 0.264 | 0.264 | 1 |
| program_by_id | latency p95 | ms | 0.345 | 0.345 | 0.345 | 1 |
| program_by_id | latency p99 | ms | 0.382 | 0.382 | 0.382 | 1 |
| program_by_id | logical_write_bytes | bytes | 1380033 | 1380033 | 1380033 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3354.309 | 3354.309 | 3354.309 | 1 |
| programs_all | cpu_ms | ms | 68590 | 68590 | 68590 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 95.286 | 95.286 | 95.286 | 1 |
| programs_all | latency p50 | ms | 64.638 | 64.638 | 64.638 | 1 |
| programs_all | latency p95 | ms | 79.431 | 79.431 | 79.431 | 1 |
| programs_all | latency p99 | ms | 83.31 | 83.31 | 83.31 | 1 |
| programs_all | logical_write_bytes | bytes | 20531849664 | 20531849664 | 20531849664 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 14.588 | 14.588 | 14.588 | 1 |
| programs_by_service | cpu_ms | ms | 890 | 890 | 890 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 3.494 | 3.494 | 3.494 | 1 |
| programs_by_service | latency p50 | ms | 1.098 | 1.098 | 1.098 | 1 |
| programs_by_service | latency p95 | ms | 1.235 | 1.235 | 1.235 | 1 |
| programs_by_service | latency p99 | ms | 1.354 | 1.354 | 1.354 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310890571 | 310890571 | 310890571 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 887.056 | 887.056 | 887.056 | 1 |
| record_by_id | cpu_ms | ms | 220 | 220 | 220 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.638 | 0.638 | 0.638 | 1 |
| record_by_id | latency p50 | ms | 0.379 | 0.379 | 0.379 | 1 |
| record_by_id | latency p95 | ms | 0.42 | 0.42 | 0.42 | 1 |
| record_by_id | latency p99 | ms | 0.433 | 0.433 | 0.433 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484667 | 1484667 | 1484667 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2497.949 | 2497.949 | 2497.949 | 1 |
| records_list | cpu_ms | ms | 1460 | 1460 | 1460 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 5.571 | 5.571 | 5.571 | 1 |
| records_list | latency p50 | ms | 1.633 | 1.633 | 1.633 | 1 |
| records_list | latency p95 | ms | 1.719 | 1.719 | 1.719 | 1 |
| records_list | latency p99 | ms | 2.211 | 2.211 | 2.211 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 595.216 | 595.216 | 595.216 | 1 |
| schedule_add | cpu_ms | ms | 480 | 480 | 480 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 4.85 | 4.85 | 4.85 | 1 |
| schedule_add | latency p50 | ms | 0.814 | 0.814 | 0.814 | 1 |
| schedule_add | latency p95 | ms | 0.973 | 0.973 | 0.973 | 1 |
| schedule_add | latency p99 | ms | 2.925 | 2.925 | 2.925 | 1 |
| schedule_add | logical_write_bytes | bytes | 46818556 | 46818556 | 46818556 | 1 |
| schedule_add | physical_write_bytes | bytes | 49487872 | 49487872 | 49487872 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1140.615 | 1140.615 | 1140.615 | 1 |
| schedule_delete | cpu_ms | ms | 410 | 410 | 410 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 4.043 | 4.043 | 4.043 | 1 |
| schedule_delete | latency p50 | ms | 0.7 | 0.7 | 0.7 | 1 |
| schedule_delete | latency p95 | ms | 0.885 | 0.885 | 0.885 | 1 |
| schedule_delete | latency p99 | ms | 2.434 | 2.434 | 2.434 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39502700 | 39502700 | 39502700 | 1 |
| schedule_delete | physical_write_bytes | bytes | 43892736 | 43892736 | 43892736 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1324.753 | 1324.753 | 1324.753 | 1 |
| schedules_list | cpu_ms | ms | 140 | 140 | 140 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.512 | 0.512 | 0.512 | 1 |
| schedules_list | latency p50 | ms | 0.3 | 0.3 | 0.3 | 1 |
| schedules_list | latency p95 | ms | 0.351 | 0.351 | 0.351 | 1 |
| schedules_list | latency p99 | ms | 0.386 | 0.386 | 0.386 | 1 |
| schedules_list | logical_write_bytes | bytes | 13921000 | 13921000 | 13921000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3071.472 | 3071.472 | 3071.472 | 1 |
| startup | data_ready max | ms | 669.989 | 669.989 | 669.989 | 1 |
| startup | data_ready p50 | ms | 658.91 | 658.91 | 658.91 | 1 |
| startup | http_ready max | ms | 76.556 | 76.556 | 76.556 | 1 |
| startup | http_ready p50 | ms | 67.904 | 67.904 | 67.904 | 1 |
| whole_run | cgroup_peak | bytes | 279871488 | 279871488 | 279871488 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 310 | 310 | 310 | 1 |
| whole_run | cpu_ms | ms | 80460 | 80460 | 80460 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 221503488 | 221503488 | 221503488 | 1 |
