# B-wal (x86_64-small-r3)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T06:54:21+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2961408 | 2961408 | 2961408 | 1 |
| idle | cgroup_current | bytes | 169975808 | 169975808 | 169975808 | 1 |
| idle | pss | bytes | 114674688 | 114674688 | 114674688 | 1 |
| idle | rss | bytes | 117256192 | 117256192 | 117256192 | 1 |
| program_by_id | cpu_ms | ms | 50 | 50 | 50 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.211 | 0.211 | 0.211 | 1 |
| program_by_id | latency p50 | ms | 0.106 | 0.106 | 0.106 | 1 |
| program_by_id | latency p95 | ms | 0.153 | 0.153 | 0.153 | 1 |
| program_by_id | latency p99 | ms | 0.172 | 0.172 | 0.172 | 1 |
| program_by_id | logical_write_bytes | bytes | 1377323 | 1377323 | 1377323 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8155.172 | 8155.172 | 8155.172 | 1 |
| programs_all | cpu_ms | ms | 43150 | 43150 | 43150 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 78.142 | 78.142 | 78.142 | 1 |
| programs_all | latency p50 | ms | 39.987 | 39.987 | 39.987 | 1 |
| programs_all | latency p95 | ms | 48.539 | 48.539 | 48.539 | 1 |
| programs_all | latency p99 | ms | 50.241 | 50.241 | 50.241 | 1 |
| programs_all | logical_write_bytes | bytes | 20531709328 | 20531709328 | 20531709328 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 23.884 | 23.884 | 23.884 | 1 |
| programs_by_service | cpu_ms | ms | 440 | 440 | 440 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.792 | 0.792 | 0.792 | 1 |
| programs_by_service | latency p50 | ms | 0.548 | 0.548 | 0.548 | 1 |
| programs_by_service | latency p95 | ms | 0.641 | 0.641 | 0.641 | 1 |
| programs_by_service | latency p99 | ms | 0.676 | 0.676 | 0.676 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310745848 | 310745848 | 310745848 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1774.867 | 1774.867 | 1774.867 | 1 |
| record_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.247 | 0.247 | 0.247 | 1 |
| record_by_id | latency p50 | ms | 0.193 | 0.193 | 0.193 | 1 |
| record_by_id | latency p95 | ms | 0.217 | 0.217 | 0.217 | 1 |
| record_by_id | latency p99 | ms | 0.229 | 0.229 | 0.229 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485275 | 1485275 | 1485275 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5068.38 | 5068.38 | 5068.38 | 1 |
| records_list | cpu_ms | ms | 880 | 880 | 880 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.198 | 1.198 | 1.198 | 1 |
| records_list | latency p50 | ms | 0.973 | 0.973 | 0.973 | 1 |
| records_list | latency p95 | ms | 1.006 | 1.006 | 1.006 | 1 |
| records_list | latency p99 | ms | 1.042 | 1.042 | 1.042 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1015.193 | 1015.193 | 1015.193 | 1 |
| schedule_add | cpu_ms | ms | 270 | 270 | 270 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 2.031 | 2.031 | 2.031 | 1 |
| schedule_add | latency p50 | ms | 0.51 | 0.51 | 0.51 | 1 |
| schedule_add | latency p95 | ms | 0.612 | 0.612 | 0.612 | 1 |
| schedule_add | latency p99 | ms | 0.776 | 0.776 | 0.776 | 1 |
| schedule_add | logical_write_bytes | bytes | 46964611 | 46964611 | 46964611 | 1 |
| schedule_add | physical_write_bytes | bytes | 49635328 | 49635328 | 49635328 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1907.054 | 1907.054 | 1907.054 | 1 |
| schedule_delete | cpu_ms | ms | 230 | 230 | 230 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 1.81 | 1.81 | 1.81 | 1 |
| schedule_delete | latency p50 | ms | 0.41 | 0.41 | 0.41 | 1 |
| schedule_delete | latency p95 | ms | 0.55 | 0.55 | 0.55 | 1 |
| schedule_delete | latency p99 | ms | 0.9 | 0.9 | 0.9 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39892684 | 39892684 | 39892684 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44285952 | 44285952 | 44285952 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 2226.542 | 2226.542 | 2226.542 | 1 |
| schedules_list | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.232 | 0.232 | 0.232 | 1 |
| schedules_list | latency p50 | ms | 0.122 | 0.122 | 0.122 | 1 |
| schedules_list | latency p95 | ms | 0.183 | 0.183 | 0.183 | 1 |
| schedules_list | latency p99 | ms | 0.198 | 0.198 | 0.198 | 1 |
| schedules_list | logical_write_bytes | bytes | 12809000 | 12809000 | 12809000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 7076.558 | 7076.558 | 7076.558 | 1 |
| startup | data_ready max | ms | 413.024 | 413.024 | 413.024 | 1 |
| startup | data_ready p50 | ms | 402.004 | 402.004 | 402.004 | 1 |
| startup | http_ready max | ms | 65.018 | 65.018 | 65.018 | 1 |
| startup | http_ready p50 | ms | 60.148 | 60.148 | 60.148 | 1 |
| whole_run | cgroup_peak | bytes | 294449152 | 294449152 | 294449152 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 200 | 200 | 200 | 1 |
| whole_run | cpu_ms | ms | 50170 | 50170 | 50170 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 236204032 | 236204032 | 236204032 | 1 |
