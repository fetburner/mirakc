# B-wal (aarch64-small-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:32:06+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2990080 | 2990080 | 2990080 | 1 |
| idle | cgroup_current | bytes | 170168320 | 170168320 | 170168320 | 1 |
| idle | pss | bytes | 114988032 | 114988032 | 114988032 | 1 |
| idle | rss | bytes | 116719616 | 116719616 | 116719616 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.25 | 0.25 | 0.25 | 1 |
| program_by_id | latency p50 | ms | 0.078 | 0.078 | 0.078 | 1 |
| program_by_id | latency p95 | ms | 0.086 | 0.086 | 0.086 | 1 |
| program_by_id | latency p99 | ms | 0.105 | 0.105 | 0.105 | 1 |
| program_by_id | logical_write_bytes | bytes | 1373218 | 1373218 | 1373218 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 11868.412 | 11868.412 | 11868.412 | 1 |
| programs_all | cpu_ms | ms | 41450 | 41450 | 41450 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 45.599 | 45.599 | 45.599 | 1 |
| programs_all | latency p50 | ms | 40.464 | 40.464 | 40.464 | 1 |
| programs_all | latency p95 | ms | 41.972 | 41.972 | 41.972 | 1 |
| programs_all | latency p99 | ms | 43.307 | 43.307 | 43.307 | 1 |
| programs_all | logical_write_bytes | bytes | 20531644008 | 20531644008 | 20531644008 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 24.634 | 24.634 | 24.634 | 1 |
| programs_by_service | cpu_ms | ms | 510 | 510 | 510 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.86 | 0.86 | 0.86 | 1 |
| programs_by_service | latency p50 | ms | 0.564 | 0.564 | 0.564 | 1 |
| programs_by_service | latency p95 | ms | 0.645 | 0.645 | 0.645 | 1 |
| programs_by_service | latency p99 | ms | 0.717 | 0.717 | 0.717 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310922568 | 310922568 | 310922568 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1738.522 | 1738.522 | 1738.522 | 1 |
| record_by_id | cpu_ms | ms | 70 | 70 | 70 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.325 | 0.325 | 0.325 | 1 |
| record_by_id | latency p50 | ms | 0.123 | 0.123 | 0.123 | 1 |
| record_by_id | latency p95 | ms | 0.136 | 0.136 | 0.136 | 1 |
| record_by_id | latency p99 | ms | 0.181 | 0.181 | 0.181 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484578 | 1484578 | 1484578 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 7754.646 | 7754.646 | 7754.646 | 1 |
| records_list | cpu_ms | ms | 830 | 830 | 830 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.538 | 1.538 | 1.538 | 1 |
| records_list | latency p50 | ms | 0.891 | 0.891 | 0.891 | 1 |
| records_list | latency p95 | ms | 0.944 | 0.944 | 0.944 | 1 |
| records_list | latency p99 | ms | 1.09 | 1.09 | 1.09 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1109.938 | 1109.938 | 1109.938 | 1 |
| schedule_add | cpu_ms | ms | 230 | 230 | 230 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.712 | 8.712 | 8.712 | 1 |
| schedule_add | latency p50 | ms | 0.421 | 0.421 | 0.421 | 1 |
| schedule_add | latency p95 | ms | 1.044 | 1.044 | 1.044 | 1 |
| schedule_add | latency p99 | ms | 2.049 | 2.049 | 2.049 | 1 |
| schedule_add | logical_write_bytes | bytes | 47138642 | 47138642 | 47138642 | 1 |
| schedule_add | physical_write_bytes | bytes | 49672192 | 49672192 | 49672192 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1929.781 | 1929.781 | 1929.781 | 1 |
| schedule_delete | cpu_ms | ms | 170 | 170 | 170 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 2.141 | 2.141 | 2.141 | 1 |
| schedule_delete | latency p50 | ms | 0.29 | 0.29 | 0.29 | 1 |
| schedule_delete | latency p95 | ms | 0.468 | 0.468 | 0.468 | 1 |
| schedule_delete | latency p99 | ms | 0.91 | 0.91 | 0.91 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39908732 | 39908732 | 39908732 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44236800 | 44236800 | 44236800 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 2888.779 | 2888.779 | 2888.779 | 1 |
| schedules_list | cpu_ms | ms | 40 | 40 | 40 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.286 | 0.286 | 0.286 | 1 |
| schedules_list | latency p50 | ms | 0.099 | 0.099 | 0.099 | 1 |
| schedules_list | latency p95 | ms | 0.107 | 0.107 | 0.107 | 1 |
| schedules_list | latency p99 | ms | 0.127 | 0.127 | 0.127 | 1 |
| schedules_list | logical_write_bytes | bytes | 14382000 | 14382000 | 14382000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 9463.507 | 9463.507 | 9463.507 | 1 |
| startup | data_ready max | ms | 359.304 | 359.304 | 359.304 | 1 |
| startup | data_ready p50 | ms | 353.867 | 353.867 | 353.867 | 1 |
| startup | http_ready max | ms | 44.804 | 44.804 | 44.804 | 1 |
| startup | http_ready p50 | ms | 38.31 | 38.31 | 38.31 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 140 | 140 | 140 | 1 |
| whole_run | cpu_ms | ms | 48060 | 48060 | 48060 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 224378880 | 224378880 | 224378880 | 1 |
