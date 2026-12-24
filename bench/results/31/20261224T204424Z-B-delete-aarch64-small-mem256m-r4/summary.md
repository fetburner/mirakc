# B-delete (aarch64-small-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:44:24+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2981888 | 2981888 | 2981888 | 1 |
| idle | cgroup_current | bytes | 171384832 | 171384832 | 171384832 | 1 |
| idle | pss | bytes | 116462592 | 116462592 | 116462592 | 1 |
| idle | rss | bytes | 118202368 | 118202368 | 118202368 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.283 | 0.283 | 0.283 | 1 |
| program_by_id | latency p50 | ms | 0.078 | 0.078 | 0.078 | 1 |
| program_by_id | latency p95 | ms | 0.088 | 0.088 | 0.088 | 1 |
| program_by_id | latency p99 | ms | 0.101 | 0.101 | 0.101 | 1 |
| program_by_id | logical_write_bytes | bytes | 1388583 | 1388583 | 1388583 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 11809.295 | 11809.295 | 11809.295 | 1 |
| programs_all | cpu_ms | ms | 47420 | 47420 | 47420 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 68.386 | 68.386 | 68.386 | 1 |
| programs_all | latency p50 | ms | 43.149 | 43.149 | 43.149 | 1 |
| programs_all | latency p95 | ms | 54.854 | 54.854 | 54.854 | 1 |
| programs_all | latency p99 | ms | 55.859 | 55.859 | 55.859 | 1 |
| programs_all | logical_write_bytes | bytes | 20531719856 | 20531719856 | 20531719856 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 21.407 | 21.407 | 21.407 | 1 |
| programs_by_service | cpu_ms | ms | 520 | 520 | 520 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.885 | 0.885 | 0.885 | 1 |
| programs_by_service | latency p50 | ms | 0.564 | 0.564 | 0.564 | 1 |
| programs_by_service | latency p95 | ms | 0.641 | 0.641 | 0.641 | 1 |
| programs_by_service | latency p99 | ms | 0.709 | 0.709 | 0.709 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310918850 | 310918850 | 310918850 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1734.894 | 1734.894 | 1734.894 | 1 |
| record_by_id | cpu_ms | ms | 60 | 60 | 60 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.254 | 0.254 | 0.254 | 1 |
| record_by_id | latency p50 | ms | 0.127 | 0.127 | 0.127 | 1 |
| record_by_id | latency p95 | ms | 0.138 | 0.138 | 0.138 | 1 |
| record_by_id | latency p99 | ms | 0.159 | 0.159 | 0.159 | 1 |
| record_by_id | logical_write_bytes | bytes | 1482445 | 1482445 | 1482445 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 7480 | 7480 | 7480 | 1 |
| records_list | cpu_ms | ms | 820 | 820 | 820 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.123 | 1.123 | 1.123 | 1 |
| records_list | latency p50 | ms | 0.897 | 0.897 | 0.897 | 1 |
| records_list | latency p95 | ms | 0.927 | 0.927 | 0.927 | 1 |
| records_list | latency p99 | ms | 0.98 | 0.98 | 0.98 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1109.42 | 1109.42 | 1109.42 | 1 |
| schedule_add | cpu_ms | ms | 330 | 330 | 330 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 92.988 | 92.988 | 92.988 | 1 |
| schedule_add | latency p50 | ms | 1.068 | 1.068 | 1.068 | 1 |
| schedule_add | latency p95 | ms | 1.338 | 1.338 | 1.338 | 1 |
| schedule_add | latency p99 | ms | 3.819 | 3.819 | 3.819 | 1 |
| schedule_add | logical_write_bytes | bytes | 76816588 | 76816588 | 76816588 | 1 |
| schedule_add | physical_write_bytes | bytes | 85495808 | 85495808 | 85495808 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 774.442 | 774.442 | 774.442 | 1 |
| schedule_delete | cpu_ms | ms | 290 | 290 | 290 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 5.712 | 5.712 | 5.712 | 1 |
| schedule_delete | latency p50 | ms | 0.979 | 0.979 | 0.979 | 1 |
| schedule_delete | latency p95 | ms | 1.112 | 1.112 | 1.112 | 1 |
| schedule_delete | latency p99 | ms | 1.711 | 1.711 | 1.711 | 1 |
| schedule_delete | logical_write_bytes | bytes | 71183252 | 71183252 | 71183252 | 1 |
| schedule_delete | physical_write_bytes | bytes | 81702912 | 81702912 | 81702912 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 974.59 | 974.59 | 974.59 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.272 | 0.272 | 0.272 | 1 |
| schedules_list | latency p50 | ms | 0.098 | 0.098 | 0.098 | 1 |
| schedules_list | latency p95 | ms | 0.105 | 0.105 | 0.105 | 1 |
| schedules_list | latency p99 | ms | 0.117 | 0.117 | 0.117 | 1 |
| schedules_list | logical_write_bytes | bytes | 12291000 | 12291000 | 12291000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 9640.954 | 9640.954 | 9640.954 | 1 |
| startup | data_ready max | ms | 371.629 | 371.629 | 371.629 | 1 |
| startup | data_ready p50 | ms | 359.92 | 359.92 | 359.92 | 1 |
| startup | http_ready max | ms | 51.331 | 51.331 | 51.331 | 1 |
| startup | http_ready p50 | ms | 43.064 | 43.064 | 43.064 | 1 |
| whole_run | cgroup_peak | bytes | 256565248 | 256565248 | 256565248 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 150 | 150 | 150 | 1 |
| whole_run | cpu_ms | ms | 54850 | 54850 | 54850 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 198348800 | 198348800 | 198348800 | 1 |
