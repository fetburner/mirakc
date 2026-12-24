# B-delete (aarch64-small-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:19:43+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2953216 | 2953216 | 2953216 | 1 |
| idle | cgroup_current | bytes | 164179968 | 164179968 | 164179968 | 1 |
| idle | pss | bytes | 109659136 | 109659136 | 109659136 | 1 |
| idle | rss | bytes | 111398912 | 111398912 | 111398912 | 1 |
| program_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.492 | 0.492 | 0.492 | 1 |
| program_by_id | latency p50 | ms | 0.316 | 0.316 | 0.316 | 1 |
| program_by_id | latency p95 | ms | 0.345 | 0.345 | 0.345 | 1 |
| program_by_id | latency p99 | ms | 0.36 | 0.36 | 0.36 | 1 |
| program_by_id | logical_write_bytes | bytes | 1384670 | 1384670 | 1384670 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 2940.173 | 2940.173 | 2940.173 | 1 |
| programs_all | cpu_ms | ms | 57780 | 57780 | 57780 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 75.86 | 75.86 | 75.86 | 1 |
| programs_all | latency p50 | ms | 54.792 | 54.792 | 54.792 | 1 |
| programs_all | latency p95 | ms | 61.236 | 61.236 | 61.236 | 1 |
| programs_all | latency p99 | ms | 63.52 | 63.52 | 63.52 | 1 |
| programs_all | logical_write_bytes | bytes | 20531734264 | 20531734264 | 20531734264 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.078 | 18.078 | 18.078 | 1 |
| programs_by_service | cpu_ms | ms | 870 | 870 | 870 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.438 | 2.438 | 2.438 | 1 |
| programs_by_service | latency p50 | ms | 1.089 | 1.089 | 1.089 | 1 |
| programs_by_service | latency p95 | ms | 1.247 | 1.247 | 1.247 | 1 |
| programs_by_service | latency p99 | ms | 1.338 | 1.338 | 1.338 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310832038 | 310832038 | 310832038 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 897.452 | 897.452 | 897.452 | 1 |
| record_by_id | cpu_ms | ms | 230 | 230 | 230 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.644 | 0.644 | 0.644 | 1 |
| record_by_id | latency p50 | ms | 0.402 | 0.402 | 0.402 | 1 |
| record_by_id | latency p95 | ms | 0.517 | 0.517 | 0.517 | 1 |
| record_by_id | latency p99 | ms | 0.561 | 0.561 | 0.561 | 1 |
| record_by_id | logical_write_bytes | bytes | 1483008 | 1483008 | 1483008 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2267.396 | 2267.396 | 2267.396 | 1 |
| records_list | cpu_ms | ms | 1270 | 1270 | 1270 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.044 | 2.044 | 2.044 | 1 |
| records_list | latency p50 | ms | 1.487 | 1.487 | 1.487 | 1 |
| records_list | latency p95 | ms | 1.562 | 1.562 | 1.562 | 1 |
| records_list | latency p99 | ms | 1.896 | 1.896 | 1.896 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 659.184 | 659.184 | 659.184 | 1 |
| schedule_add | cpu_ms | ms | 900 | 900 | 900 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 4.665 | 4.665 | 4.665 | 1 |
| schedule_add | latency p50 | ms | 2.012 | 2.012 | 2.012 | 1 |
| schedule_add | latency p95 | ms | 2.548 | 2.548 | 2.548 | 1 |
| schedule_add | latency p99 | ms | 2.944 | 2.944 | 2.944 | 1 |
| schedule_add | logical_write_bytes | bytes | 76921044 | 76921044 | 76921044 | 1 |
| schedule_add | physical_write_bytes | bytes | 82968576 | 82968576 | 82968576 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 477.82 | 477.82 | 477.82 | 1 |
| schedule_delete | cpu_ms | ms | 830 | 830 | 830 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 3.058 | 3.058 | 3.058 | 1 |
| schedule_delete | latency p50 | ms | 1.84 | 1.84 | 1.84 | 1 |
| schedule_delete | latency p95 | ms | 2.226 | 2.226 | 2.226 | 1 |
| schedule_delete | latency p99 | ms | 2.493 | 2.493 | 2.493 | 1 |
| schedule_delete | logical_write_bytes | bytes | 70810364 | 70810364 | 70810364 | 1 |
| schedule_delete | physical_write_bytes | bytes | 78995456 | 78995456 | 78995456 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 527.264 | 527.264 | 527.264 | 1 |
| schedules_list | cpu_ms | ms | 160 | 160 | 160 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.482 | 0.482 | 0.482 | 1 |
| schedules_list | latency p50 | ms | 0.365 | 0.365 | 0.365 | 1 |
| schedules_list | latency p95 | ms | 0.395 | 0.395 | 0.395 | 1 |
| schedules_list | latency p99 | ms | 0.415 | 0.415 | 0.415 | 1 |
| schedules_list | logical_write_bytes | bytes | 14222000 | 14222000 | 14222000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2583.306 | 2583.306 | 2583.306 | 1 |
| startup | data_ready max | ms | 1283.257 | 1283.257 | 1283.257 | 1 |
| startup | data_ready p50 | ms | 765.146 | 765.146 | 765.146 | 1 |
| startup | http_ready max | ms | 473.688 | 473.688 | 473.688 | 1 |
| startup | http_ready p50 | ms | 64.492 | 64.492 | 64.492 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 270 | 270 | 270 | 1 |
| whole_run | cpu_ms | ms | 68730 | 68730 | 68730 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 225226752 | 225226752 | 225226752 | 1 |
