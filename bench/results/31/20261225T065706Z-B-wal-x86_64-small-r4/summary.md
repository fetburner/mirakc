# B-wal (x86_64-small-r4)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:57:07+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2994176 | 2994176 | 2994176 | 1 |
| idle | cgroup_current | bytes | 169738240 | 169738240 | 169738240 | 1 |
| idle | pss | bytes | 114222080 | 114222080 | 114222080 | 1 |
| idle | rss | bytes | 116740096 | 116740096 | 116740096 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.313 | 0.313 | 0.313 | 1 |
| program_by_id | latency p50 | ms | 0.119 | 0.119 | 0.119 | 1 |
| program_by_id | latency p95 | ms | 0.186 | 0.186 | 0.186 | 1 |
| program_by_id | latency p99 | ms | 0.209 | 0.209 | 0.209 | 1 |
| program_by_id | logical_write_bytes | bytes | 1377323 | 1377323 | 1377323 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 7112.495 | 7112.495 | 7112.495 | 1 |
| programs_all | cpu_ms | ms | 44920 | 44920 | 44920 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 61.226 | 61.226 | 61.226 | 1 |
| programs_all | latency p50 | ms | 45.218 | 45.218 | 45.218 | 1 |
| programs_all | latency p95 | ms | 49.737 | 49.737 | 49.737 | 1 |
| programs_all | latency p99 | ms | 54.666 | 54.666 | 54.666 | 1 |
| programs_all | logical_write_bytes | bytes | 20531860560 | 20531860560 | 20531860560 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 21.944 | 21.944 | 21.944 | 1 |
| programs_by_service | cpu_ms | ms | 620 | 620 | 620 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.442 | 1.442 | 1.442 | 1 |
| programs_by_service | latency p50 | ms | 0.741 | 0.741 | 0.741 | 1 |
| programs_by_service | latency p95 | ms | 0.872 | 0.872 | 0.872 | 1 |
| programs_by_service | latency p99 | ms | 0.909 | 0.909 | 0.909 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310745848 | 310745848 | 310745848 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1294.829 | 1294.829 | 1294.829 | 1 |
| record_by_id | cpu_ms | ms | 130 | 130 | 130 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.377 | 0.377 | 0.377 | 1 |
| record_by_id | latency p50 | ms | 0.243 | 0.243 | 0.243 | 1 |
| record_by_id | latency p95 | ms | 0.322 | 0.322 | 0.322 | 1 |
| record_by_id | latency p99 | ms | 0.344 | 0.344 | 0.344 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485275 | 1485275 | 1485275 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 3821.978 | 3821.978 | 3821.978 | 1 |
| records_list | cpu_ms | ms | 900 | 900 | 900 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.237 | 1.237 | 1.237 | 1 |
| records_list | latency p50 | ms | 1.044 | 1.044 | 1.044 | 1 |
| records_list | latency p95 | ms | 1.131 | 1.131 | 1.131 | 1 |
| records_list | latency p99 | ms | 1.164 | 1.164 | 1.164 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 930.099 | 930.099 | 930.099 | 1 |
| schedule_add | cpu_ms | ms | 360 | 360 | 360 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 5.776 | 5.776 | 5.776 | 1 |
| schedule_add | latency p50 | ms | 0.773 | 0.773 | 0.773 | 1 |
| schedule_add | latency p95 | ms | 0.919 | 0.919 | 0.919 | 1 |
| schedule_add | latency p99 | ms | 1.507 | 1.507 | 1.507 | 1 |
| schedule_add | logical_write_bytes | bytes | 47080203 | 47080203 | 47080203 | 1 |
| schedule_add | physical_write_bytes | bytes | 49754112 | 49754112 | 49754112 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1230.795 | 1230.795 | 1230.795 | 1 |
| schedule_delete | cpu_ms | ms | 300 | 300 | 300 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 5.102 | 5.102 | 5.102 | 1 |
| schedule_delete | latency p50 | ms | 0.637 | 0.637 | 0.637 | 1 |
| schedule_delete | latency p95 | ms | 0.807 | 0.807 | 0.807 | 1 |
| schedule_delete | latency p99 | ms | 1.05 | 1.05 | 1.05 | 1 |
| schedule_delete | logical_write_bytes | bytes | 40098988 | 40098988 | 40098988 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44494848 | 44494848 | 44494848 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1492.943 | 1492.943 | 1492.943 | 1 |
| schedules_list | cpu_ms | ms | 90 | 90 | 90 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.409 | 0.409 | 0.409 | 1 |
| schedules_list | latency p50 | ms | 0.222 | 0.222 | 0.222 | 1 |
| schedules_list | latency p95 | ms | 0.258 | 0.258 | 0.258 | 1 |
| schedules_list | latency p99 | ms | 0.271 | 0.271 | 0.271 | 1 |
| schedules_list | logical_write_bytes | bytes | 12659000 | 12659000 | 12659000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 4134.437 | 4134.437 | 4134.437 | 1 |
| startup | data_ready max | ms | 1682.767 | 1682.767 | 1682.767 | 1 |
| startup | data_ready p50 | ms | 1272.172 | 1272.172 | 1272.172 | 1 |
| startup | http_ready max | ms | 1082.609 | 1082.609 | 1082.609 | 1 |
| startup | http_ready p50 | ms | 462.296 | 462.296 | 462.296 | 1 |
| whole_run | cgroup_peak | bytes | 283922432 | 283922432 | 283922432 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 210 | 210 | 210 | 1 |
| whole_run | cpu_ms | ms | 52590 | 52590 | 52590 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 225595392 | 225595392 | 225595392 | 1 |
