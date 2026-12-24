# B-delete (x86_64-small-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:01:13+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2916352 | 2916352 | 2916352 | 1 |
| idle | cgroup_current | bytes | 174751744 | 174751744 | 174751744 | 1 |
| idle | pss | bytes | 119560192 | 119560192 | 119560192 | 1 |
| idle | rss | bytes | 122138624 | 122138624 | 122138624 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.38 | 0.38 | 0.38 | 1 |
| program_by_id | latency p50 | ms | 0.109 | 0.109 | 0.109 | 1 |
| program_by_id | latency p95 | ms | 0.147 | 0.147 | 0.147 | 1 |
| program_by_id | latency p99 | ms | 0.167 | 0.167 | 0.167 | 1 |
| program_by_id | logical_write_bytes | bytes | 1384457 | 1384457 | 1384457 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8045.181 | 8045.181 | 8045.181 | 1 |
| programs_all | cpu_ms | ms | 54620 | 54620 | 54620 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 80.078 | 80.078 | 80.078 | 1 |
| programs_all | latency p50 | ms | 52.196 | 52.196 | 52.196 | 1 |
| programs_all | latency p95 | ms | 66.771 | 66.771 | 66.771 | 1 |
| programs_all | latency p99 | ms | 69.318 | 69.318 | 69.318 | 1 |
| programs_all | logical_write_bytes | bytes | 20531873088 | 20531873088 | 20531873088 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.955 | 17.955 | 17.955 | 1 |
| programs_by_service | cpu_ms | ms | 640 | 640 | 640 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.993 | 0.993 | 0.993 | 1 |
| programs_by_service | latency p50 | ms | 0.784 | 0.784 | 0.784 | 1 |
| programs_by_service | latency p95 | ms | 0.903 | 0.903 | 0.903 | 1 |
| programs_by_service | latency p99 | ms | 0.95 | 0.95 | 0.95 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310998809 | 310998809 | 310998809 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1246.886 | 1246.886 | 1246.886 | 1 |
| record_by_id | cpu_ms | ms | 120 | 120 | 120 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.48 | 0.48 | 0.48 | 1 |
| record_by_id | latency p50 | ms | 0.195 | 0.195 | 0.195 | 1 |
| record_by_id | latency p95 | ms | 0.245 | 0.245 | 0.245 | 1 |
| record_by_id | latency p99 | ms | 0.273 | 0.273 | 0.273 | 1 |
| record_by_id | logical_write_bytes | bytes | 1482931 | 1482931 | 1482931 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 4794.331 | 4794.331 | 4794.331 | 1 |
| records_list | cpu_ms | ms | 810 | 810 | 810 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 4.936 | 4.936 | 4.936 | 1 |
| records_list | latency p50 | ms | 0.903 | 0.903 | 0.903 | 1 |
| records_list | latency p95 | ms | 1.04 | 1.04 | 1.04 | 1 |
| records_list | latency p99 | ms | 1.129 | 1.129 | 1.129 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1059.06 | 1059.06 | 1059.06 | 1 |
| schedule_add | cpu_ms | ms | 520 | 520 | 520 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 2.878 | 2.878 | 2.878 | 1 |
| schedule_add | latency p50 | ms | 1.169 | 1.169 | 1.169 | 1 |
| schedule_add | latency p95 | ms | 1.483 | 1.483 | 1.483 | 1 |
| schedule_add | latency p99 | ms | 1.664 | 1.664 | 1.664 | 1 |
| schedule_add | logical_write_bytes | bytes | 77061383 | 77061383 | 77061383 | 1 |
| schedule_add | physical_write_bytes | bytes | 83111936 | 83111936 | 83111936 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 820.203 | 820.203 | 820.203 | 1 |
| schedule_delete | cpu_ms | ms | 470 | 470 | 470 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 2.104 | 2.104 | 2.104 | 1 |
| schedule_delete | latency p50 | ms | 0.984 | 0.984 | 0.984 | 1 |
| schedule_delete | latency p95 | ms | 1.17 | 1.17 | 1.17 | 1 |
| schedule_delete | latency p99 | ms | 1.283 | 1.283 | 1.283 | 1 |
| schedule_delete | logical_write_bytes | bytes | 70732092 | 70732092 | 70732092 | 1 |
| schedule_delete | physical_write_bytes | bytes | 78917632 | 78917632 | 78917632 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 990.268 | 990.268 | 990.268 | 1 |
| schedules_list | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.464 | 0.464 | 0.464 | 1 |
| schedules_list | latency p50 | ms | 0.138 | 0.138 | 0.138 | 1 |
| schedules_list | latency p95 | ms | 0.183 | 0.183 | 0.183 | 1 |
| schedules_list | latency p99 | ms | 0.205 | 0.205 | 0.205 | 1 |
| schedules_list | logical_write_bytes | bytes | 12265000 | 12265000 | 12265000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6556.678 | 6556.678 | 6556.678 | 1 |
| startup | data_ready max | ms | 443.724 | 443.724 | 443.724 | 1 |
| startup | data_ready p50 | ms | 437.251 | 437.251 | 437.251 | 1 |
| startup | http_ready max | ms | 74.47 | 74.47 | 74.47 | 1 |
| startup | http_ready p50 | ms | 66.378 | 66.378 | 66.378 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 190 | 190 | 190 | 1 |
| whole_run | cpu_ms | ms | 63350 | 63350 | 63350 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 215166976 | 215166976 | 215166976 | 1 |
