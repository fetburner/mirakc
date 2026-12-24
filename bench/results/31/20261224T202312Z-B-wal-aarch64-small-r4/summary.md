# B-wal (aarch64-small-r4)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:23:12+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2949120 | 2949120 | 2949120 | 1 |
| idle | cgroup_current | bytes | 175988736 | 175988736 | 175988736 | 1 |
| idle | pss | bytes | 121189376 | 121189376 | 121189376 | 1 |
| idle | rss | bytes | 122925056 | 122925056 | 122925056 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.238 | 0.238 | 0.238 | 1 |
| program_by_id | latency p50 | ms | 0.079 | 0.079 | 0.079 | 1 |
| program_by_id | latency p95 | ms | 0.087 | 0.087 | 0.087 | 1 |
| program_by_id | latency p99 | ms | 0.101 | 0.101 | 0.101 | 1 |
| program_by_id | logical_write_bytes | bytes | 1391074 | 1391074 | 1391074 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 11721.358 | 11721.358 | 11721.358 | 1 |
| programs_all | cpu_ms | ms | 48860 | 48860 | 48860 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 109.421 | 109.421 | 109.421 | 1 |
| programs_all | latency p50 | ms | 43.098 | 43.098 | 43.098 | 1 |
| programs_all | latency p95 | ms | 59.046 | 59.046 | 59.046 | 1 |
| programs_all | latency p99 | ms | 60.173 | 60.173 | 60.173 | 1 |
| programs_all | logical_write_bytes | bytes | 20531720656 | 20531720656 | 20531720656 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 20.77 | 20.77 | 20.77 | 1 |
| programs_by_service | cpu_ms | ms | 530 | 530 | 530 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.985 | 0.985 | 0.985 | 1 |
| programs_by_service | latency p50 | ms | 0.578 | 0.578 | 0.578 | 1 |
| programs_by_service | latency p95 | ms | 0.683 | 0.683 | 0.683 | 1 |
| programs_by_service | latency p99 | ms | 0.74 | 0.74 | 0.74 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310885200 | 310885200 | 310885200 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1694.195 | 1694.195 | 1694.195 | 1 |
| record_by_id | cpu_ms | ms | 70 | 70 | 70 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.319 | 0.319 | 0.319 | 1 |
| record_by_id | latency p50 | ms | 0.121 | 0.121 | 0.121 | 1 |
| record_by_id | latency p95 | ms | 0.131 | 0.131 | 0.131 | 1 |
| record_by_id | latency p99 | ms | 0.147 | 0.147 | 0.147 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480271 | 1480271 | 1480271 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 7989.421 | 7989.421 | 7989.421 | 1 |
| records_list | cpu_ms | ms | 820 | 820 | 820 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.136 | 1.136 | 1.136 | 1 |
| records_list | latency p50 | ms | 0.889 | 0.889 | 0.889 | 1 |
| records_list | latency p95 | ms | 0.924 | 0.924 | 0.924 | 1 |
| records_list | latency p99 | ms | 0.979 | 0.979 | 0.979 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1119.363 | 1119.363 | 1119.363 | 1 |
| schedule_add | cpu_ms | ms | 190 | 190 | 190 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 2.949 | 2.949 | 2.949 | 1 |
| schedule_add | latency p50 | ms | 0.338 | 0.338 | 0.338 | 1 |
| schedule_add | latency p95 | ms | 0.5 | 0.5 | 0.5 | 1 |
| schedule_add | latency p99 | ms | 0.784 | 0.784 | 0.784 | 1 |
| schedule_add | logical_write_bytes | bytes | 46799358 | 46799358 | 46799358 | 1 |
| schedule_add | physical_write_bytes | bytes | 49512448 | 49512448 | 49512448 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 2552.573 | 2552.573 | 2552.573 | 1 |
| schedule_delete | cpu_ms | ms | 170 | 170 | 170 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 1.934 | 1.934 | 1.934 | 1 |
| schedule_delete | latency p50 | ms | 0.278 | 0.278 | 0.278 | 1 |
| schedule_delete | latency p95 | ms | 0.411 | 0.411 | 0.411 | 1 |
| schedule_delete | latency p99 | ms | 0.625 | 0.625 | 0.625 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39752380 | 39752380 | 39752380 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44130304 | 44130304 | 44130304 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 3110.98 | 3110.98 | 3110.98 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.231 | 0.231 | 0.231 | 1 |
| schedules_list | latency p50 | ms | 0.1 | 0.1 | 0.1 | 1 |
| schedules_list | latency p95 | ms | 0.106 | 0.106 | 0.106 | 1 |
| schedules_list | latency p99 | ms | 0.119 | 0.119 | 0.119 | 1 |
| schedules_list | logical_write_bytes | bytes | 15172000 | 15172000 | 15172000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 9463.229 | 9463.229 | 9463.229 | 1 |
| startup | data_ready max | ms | 361.033 | 361.033 | 361.033 | 1 |
| startup | data_ready p50 | ms | 355.36 | 355.36 | 355.36 | 1 |
| startup | http_ready max | ms | 46.824 | 46.824 | 46.824 | 1 |
| startup | http_ready p50 | ms | 39.022 | 39.022 | 39.022 | 1 |
| whole_run | cgroup_peak | bytes | 267112448 | 267112448 | 267112448 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 150 | 150 | 150 | 1 |
| whole_run | cpu_ms | ms | 56190 | 56190 | 56190 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 208629760 | 208629760 | 208629760 | 1 |
