# B-wal (x86_64-small-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:39:34+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2899968 | 2899968 | 2899968 | 1 |
| idle | cgroup_current | bytes | 177422336 | 177422336 | 177422336 | 1 |
| idle | pss | bytes | 122061824 | 122061824 | 122061824 | 1 |
| idle | rss | bytes | 124563456 | 124563456 | 124563456 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.221 | 0.221 | 0.221 | 1 |
| program_by_id | latency p50 | ms | 0.106 | 0.106 | 0.106 | 1 |
| program_by_id | latency p95 | ms | 0.155 | 0.155 | 0.155 | 1 |
| program_by_id | latency p99 | ms | 0.173 | 0.173 | 0.173 | 1 |
| program_by_id | logical_write_bytes | bytes | 1373218 | 1373218 | 1373218 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8311.244 | 8311.244 | 8311.244 | 1 |
| programs_all | cpu_ms | ms | 42880 | 42880 | 42880 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 81.145 | 81.145 | 81.145 | 1 |
| programs_all | latency p50 | ms | 38.551 | 38.551 | 38.551 | 1 |
| programs_all | latency p95 | ms | 52.244 | 52.244 | 52.244 | 1 |
| programs_all | latency p99 | ms | 55.069 | 55.069 | 55.069 | 1 |
| programs_all | logical_write_bytes | bytes | 20531699584 | 20531699584 | 20531699584 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 24.061 | 24.061 | 24.061 | 1 |
| programs_by_service | cpu_ms | ms | 420 | 420 | 420 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.72 | 0.72 | 0.72 | 1 |
| programs_by_service | latency p50 | ms | 0.514 | 0.514 | 0.514 | 1 |
| programs_by_service | latency p95 | ms | 0.596 | 0.596 | 0.596 | 1 |
| programs_by_service | latency p99 | ms | 0.637 | 0.637 | 0.637 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310922568 | 310922568 | 310922568 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1894.68 | 1894.68 | 1894.68 | 1 |
| record_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.271 | 0.271 | 0.271 | 1 |
| record_by_id | latency p50 | ms | 0.171 | 0.171 | 0.171 | 1 |
| record_by_id | latency p95 | ms | 0.232 | 0.232 | 0.232 | 1 |
| record_by_id | latency p99 | ms | 0.245 | 0.245 | 0.245 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484578 | 1484578 | 1484578 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5328.954 | 5328.954 | 5328.954 | 1 |
| records_list | cpu_ms | ms | 890 | 890 | 890 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 3.179 | 3.179 | 3.179 | 1 |
| records_list | latency p50 | ms | 0.977 | 0.977 | 0.977 | 1 |
| records_list | latency p95 | ms | 1.042 | 1.042 | 1.042 | 1 |
| records_list | latency p99 | ms | 1.197 | 1.197 | 1.197 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1000.805 | 1000.805 | 1000.805 | 1 |
| schedule_add | cpu_ms | ms | 260 | 260 | 260 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 3.134 | 3.134 | 3.134 | 1 |
| schedule_add | latency p50 | ms | 0.501 | 0.501 | 0.501 | 1 |
| schedule_add | latency p95 | ms | 0.611 | 0.611 | 0.611 | 1 |
| schedule_add | latency p99 | ms | 1.283 | 1.283 | 1.283 | 1 |
| schedule_add | logical_write_bytes | bytes | 46836924 | 46836924 | 46836924 | 1 |
| schedule_add | physical_write_bytes | bytes | 49393664 | 49393664 | 49393664 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1923.723 | 1923.723 | 1923.723 | 1 |
| schedule_delete | cpu_ms | ms | 240 | 240 | 240 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 1.902 | 1.902 | 1.902 | 1 |
| schedule_delete | latency p50 | ms | 0.405 | 0.405 | 0.405 | 1 |
| schedule_delete | latency p95 | ms | 0.536 | 0.536 | 0.536 | 1 |
| schedule_delete | latency p99 | ms | 0.671 | 0.671 | 0.671 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39629036 | 39629036 | 39629036 | 1 |
| schedule_delete | physical_write_bytes | bytes | 43945984 | 43945984 | 43945984 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 2255.749 | 2255.749 | 2255.749 | 1 |
| schedules_list | cpu_ms | ms | 40 | 40 | 40 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.18 | 0.18 | 0.18 | 1 |
| schedules_list | latency p50 | ms | 0.119 | 0.119 | 0.119 | 1 |
| schedules_list | latency p95 | ms | 0.14 | 0.14 | 0.14 | 1 |
| schedules_list | latency p99 | ms | 0.154 | 0.154 | 0.154 | 1 |
| schedules_list | logical_write_bytes | bytes | 11251000 | 11251000 | 11251000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 7763.879 | 7763.879 | 7763.879 | 1 |
| startup | data_ready max | ms | 411.619 | 411.619 | 411.619 | 1 |
| startup | data_ready p50 | ms | 403.71 | 403.71 | 403.71 | 1 |
| startup | http_ready max | ms | 64.047 | 64.047 | 64.047 | 1 |
| startup | http_ready p50 | ms | 62.551 | 62.551 | 62.551 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 210 | 210 | 210 | 1 |
| whole_run | cpu_ms | ms | 50070 | 50070 | 50070 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 235544576 | 235544576 | 235544576 | 1 |
