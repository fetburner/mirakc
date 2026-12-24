# A (aarch64-large-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T15:07:54+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1600719 | 1600719 | 1600719 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 241270784 | 241270784 | 241270784 | 1 |
| idle | pss | bytes | 103326720 | 103326720 | 103326720 | 1 |
| idle | rss | bytes | 105005056 | 105005056 | 105005056 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 1.372 | 1.372 | 1.372 | 1 |
| program_by_id | latency p50 | ms | 0.303 | 0.303 | 0.303 | 1 |
| program_by_id | latency p95 | ms | 0.334 | 0.334 | 0.334 | 1 |
| program_by_id | latency p99 | ms | 0.364 | 0.364 | 0.364 | 1 |
| program_by_id | logical_write_bytes | bytes | 1380153 | 1380153 | 1380153 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3039.283 | 3039.283 | 3039.283 | 1 |
| programs_all | cpu_ms | ms | 57670 | 57670 | 57670 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 71.611 | 71.611 | 71.611 | 1 |
| programs_all | latency p50 | ms | 54.96 | 54.96 | 54.96 | 1 |
| programs_all | latency p95 | ms | 61.22 | 61.22 | 61.22 | 1 |
| programs_all | latency p99 | ms | 64.921 | 64.921 | 64.921 | 1 |
| programs_all | logical_write_bytes | bytes | 20531739064 | 20531739064 | 20531739064 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.054 | 18.054 | 18.054 | 1 |
| programs_by_service | cpu_ms | ms | 900 | 900 | 900 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.332 | 1.332 | 1.332 | 1 |
| programs_by_service | latency p50 | ms | 1.104 | 1.104 | 1.104 | 1 |
| programs_by_service | latency p95 | ms | 1.217 | 1.217 | 1.217 | 1 |
| programs_by_service | latency p99 | ms | 1.27 | 1.27 | 1.27 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311118107 | 311118107 | 311118107 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 879.469 | 879.469 | 879.469 | 1 |
| record_by_id | cpu_ms | ms | 240 | 240 | 240 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.811 | 0.811 | 0.811 | 1 |
| record_by_id | latency p50 | ms | 0.424 | 0.424 | 0.424 | 1 |
| record_by_id | latency p95 | ms | 0.622 | 0.622 | 0.622 | 1 |
| record_by_id | latency p99 | ms | 0.683 | 0.683 | 0.683 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474061 | 1474061 | 1474061 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2067.594 | 2067.594 | 2067.594 | 1 |
| records_list | cpu_ms | ms | 558440 | 558440 | 558440 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1625.639 | 1625.639 | 1625.639 | 1 |
| records_list | latency p50 | ms | 1328.455 | 1328.455 | 1328.455 | 1 |
| records_list | latency p95 | ms | 1384.754 | 1384.754 | 1384.754 | 1 |
| records_list | latency p99 | ms | 1425.576 | 1425.576 | 1425.576 | 1 |
| records_list | logical_write_bytes | bytes | 12853820408 | 12853820408 | 12853820408 | 1 |
| records_list | physical_write_bytes | bytes | 30654464 | 30654464 | 30654464 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 0.776 | 0.776 | 0.776 | 1 |
| schedule_add | cpu_ms | ms | 5580 | 5580 | 5580 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 14.41 | 14.41 | 14.41 | 1 |
| schedule_add | latency p50 | ms | 8.335 | 8.335 | 8.335 | 1 |
| schedule_add | latency p95 | ms | 10.136 | 10.136 | 10.136 | 1 |
| schedule_add | latency p99 | ms | 10.934 | 10.934 | 10.934 | 1 |
| schedule_add | logical_write_bytes | bytes | 2601487872 | 2601487872 | 2601487872 | 1 |
| schedule_add | physical_write_bytes | bytes | 2601947136 | 2601947136 | 2601947136 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 121.484 | 121.484 | 121.484 | 1 |
| schedule_delete | cpu_ms | ms | 5860 | 5860 | 5860 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 11.392 | 11.392 | 11.392 | 1 |
| schedule_delete | latency p50 | ms | 7.768 | 7.768 | 7.768 | 1 |
| schedule_delete | latency p95 | ms | 10.046 | 10.046 | 10.046 | 1 |
| schedule_delete | latency p99 | ms | 10.538 | 10.538 | 10.538 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2766976695 | 2766976695 | 2766976695 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2769039360 | 2769039360 | 2769039360 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 128.197 | 128.197 | 128.197 | 1 |
| schedules_list | cpu_ms | ms | 3890 | 3890 | 3890 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 4.976 | 4.976 | 4.976 | 1 |
| schedules_list | latency p50 | ms | 4.365 | 4.365 | 4.365 | 1 |
| schedules_list | latency p95 | ms | 4.676 | 4.676 | 4.676 | 1 |
| schedules_list | latency p99 | ms | 4.754 | 4.754 | 4.754 | 1 |
| schedules_list | logical_write_bytes | bytes | 1281376000 | 1281376000 | 1281376000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 226.309 | 226.309 | 226.309 | 1 |
| startup | data_ready max | ms | 3644.961 | 3644.961 | 3644.961 | 1 |
| startup | data_ready p50 | ms | 3559.246 | 3559.246 | 3559.246 | 1 |
| startup | http_ready max | ms | 62.657 | 62.657 | 62.657 | 1 |
| startup | http_ready p50 | ms | 53.248 | 53.248 | 53.248 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 280 | 280 | 280 | 1 |
| whole_run | cpu_ms | ms | 697740 | 697740 | 697740 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 243662848 | 243662848 | 243662848 | 1 |
