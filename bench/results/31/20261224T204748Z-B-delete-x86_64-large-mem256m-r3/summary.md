# B-delete (x86_64-large-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:47:48+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 27324416 | 27324416 | 27324416 | 1 |
| idle | cgroup_current | bytes | 241127424 | 241127424 | 241127424 | 1 |
| idle | pss | bytes | 176693248 | 176693248 | 176693248 | 1 |
| idle | rss | bytes | 179249152 | 179249152 | 179249152 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.3 | 0.3 | 0.3 | 1 |
| program_by_id | latency p50 | ms | 0.107 | 0.107 | 0.107 | 1 |
| program_by_id | latency p95 | ms | 0.135 | 0.135 | 0.135 | 1 |
| program_by_id | latency p99 | ms | 0.156 | 0.156 | 0.156 | 1 |
| program_by_id | logical_write_bytes | bytes | 1363897 | 1363897 | 1363897 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8420.268 | 8420.268 | 8420.268 | 1 |
| programs_all | cpu_ms | ms | 51930 | 51930 | 51930 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 67.713 | 67.713 | 67.713 | 1 |
| programs_all | latency p50 | ms | 50.833 | 50.833 | 50.833 | 1 |
| programs_all | latency p95 | ms | 62.647 | 62.647 | 62.647 | 1 |
| programs_all | latency p99 | ms | 65.757 | 65.757 | 65.757 | 1 |
| programs_all | logical_write_bytes | bytes | 20531870848 | 20531870848 | 20531870848 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.676 | 18.676 | 18.676 | 1 |
| programs_by_service | cpu_ms | ms | 610 | 610 | 610 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.923 | 2.923 | 2.923 | 1 |
| programs_by_service | latency p50 | ms | 0.732 | 0.732 | 0.732 | 1 |
| programs_by_service | latency p95 | ms | 0.83 | 0.83 | 0.83 | 1 |
| programs_by_service | latency p99 | ms | 0.871 | 0.871 | 0.871 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311068898 | 311068898 | 311068898 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1321.408 | 1321.408 | 1321.408 | 1 |
| record_by_id | cpu_ms | ms | 120 | 120 | 120 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.295 | 0.295 | 0.295 | 1 |
| record_by_id | latency p50 | ms | 0.204 | 0.204 | 0.204 | 1 |
| record_by_id | latency p95 | ms | 0.253 | 0.253 | 0.253 | 1 |
| record_by_id | latency p99 | ms | 0.271 | 0.271 | 0.271 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474026 | 1474026 | 1474026 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 4595.548 | 4595.548 | 4595.548 | 1 |
| records_list | cpu_ms | ms | 74340 | 74340 | 74340 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 83.092 | 83.092 | 83.092 | 1 |
| records_list | latency p50 | ms | 75.631 | 75.631 | 75.631 | 1 |
| records_list | latency p95 | ms | 79.686 | 79.686 | 79.686 | 1 |
| records_list | latency p99 | ms | 81.992 | 81.992 | 81.992 | 1 |
| records_list | logical_write_bytes | bytes | 12743643000 | 12743643000 | 12743643000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 13.187 | 13.187 | 13.187 | 1 |
| schedule_add | cpu_ms | ms | 550 | 550 | 550 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 2.365 | 2.365 | 2.365 | 1 |
| schedule_add | latency p50 | ms | 1.191 | 1.191 | 1.191 | 1 |
| schedule_add | latency p95 | ms | 1.455 | 1.455 | 1.455 | 1 |
| schedule_add | latency p99 | ms | 1.664 | 1.664 | 1.664 | 1 |
| schedule_add | logical_write_bytes | bytes | 79387420 | 79387420 | 79387420 | 1 |
| schedule_add | physical_write_bytes | bytes | 85819392 | 85819392 | 85819392 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 815.793 | 815.793 | 815.793 | 1 |
| schedule_delete | cpu_ms | ms | 490 | 490 | 490 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 1.999 | 1.999 | 1.999 | 1 |
| schedule_delete | latency p50 | ms | 0.992 | 0.992 | 0.992 | 1 |
| schedule_delete | latency p95 | ms | 1.231 | 1.231 | 1.231 | 1 |
| schedule_delete | latency p99 | ms | 1.423 | 1.423 | 1.423 | 1 |
| schedule_delete | logical_write_bytes | bytes | 69261164 | 69261164 | 69261164 | 1 |
| schedule_delete | physical_write_bytes | bytes | 77635584 | 77635584 | 77635584 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 966.723 | 966.723 | 966.723 | 1 |
| schedules_list | cpu_ms | ms | 2550 | 2550 | 2550 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 3.31 | 3.31 | 3.31 | 1 |
| schedules_list | latency p50 | ms | 2.839 | 2.839 | 2.839 | 1 |
| schedules_list | latency p95 | ms | 2.904 | 2.904 | 2.904 | 1 |
| schedules_list | latency p99 | ms | 2.939 | 2.939 | 2.939 | 1 |
| schedules_list | logical_write_bytes | bytes | 1287996000 | 1287996000 | 1287996000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 349.251 | 349.251 | 349.251 | 1 |
| startup | data_ready max | ms | 675.187 | 675.187 | 675.187 | 1 |
| startup | data_ready p50 | ms | 660.345 | 660.345 | 660.345 | 1 |
| startup | http_ready max | ms | 81.281 | 81.281 | 81.281 | 1 |
| startup | http_ready p50 | ms | 68.992 | 68.992 | 68.992 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 200 | 200 | 200 | 1 |
| whole_run | cpu_ms | ms | 144280 | 144280 | 144280 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 249737216 | 249737216 | 249737216 | 1 |
