# B-delete (aarch64-small-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:46:27+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2932736 | 2932736 | 2932736 | 1 |
| idle | cgroup_current | bytes | 165163008 | 165163008 | 165163008 | 1 |
| idle | pss | bytes | 110269440 | 110269440 | 110269440 | 1 |
| idle | rss | bytes | 112009216 | 112009216 | 112009216 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.392 | 0.392 | 0.392 | 1 |
| program_by_id | latency p50 | ms | 0.303 | 0.303 | 0.303 | 1 |
| program_by_id | latency p95 | ms | 0.332 | 0.332 | 0.332 | 1 |
| program_by_id | latency p99 | ms | 0.343 | 0.343 | 0.343 | 1 |
| program_by_id | logical_write_bytes | bytes | 1385161 | 1385161 | 1385161 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3048.655 | 3048.655 | 3048.655 | 1 |
| programs_all | cpu_ms | ms | 55800 | 55800 | 55800 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 65.485 | 65.485 | 65.485 | 1 |
| programs_all | latency p50 | ms | 53.249 | 53.249 | 53.249 | 1 |
| programs_all | latency p95 | ms | 59.982 | 59.982 | 59.982 | 1 |
| programs_all | latency p99 | ms | 62.488 | 62.488 | 62.488 | 1 |
| programs_all | logical_write_bytes | bytes | 20531731872 | 20531731872 | 20531731872 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.583 | 18.583 | 18.583 | 1 |
| programs_by_service | cpu_ms | ms | 810 | 810 | 810 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.789 | 1.789 | 1.789 | 1 |
| programs_by_service | latency p50 | ms | 1.011 | 1.011 | 1.011 | 1 |
| programs_by_service | latency p95 | ms | 1.14 | 1.14 | 1.14 | 1 |
| programs_by_service | latency p99 | ms | 1.207 | 1.207 | 1.207 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311229675 | 311229675 | 311229675 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 949.757 | 949.757 | 949.757 | 1 |
| record_by_id | cpu_ms | ms | 240 | 240 | 240 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.635 | 0.635 | 0.635 | 1 |
| record_by_id | latency p50 | ms | 0.418 | 0.418 | 0.418 | 1 |
| record_by_id | latency p95 | ms | 0.532 | 0.532 | 0.532 | 1 |
| record_by_id | latency p99 | ms | 0.559 | 0.559 | 0.559 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477511 | 1477511 | 1477511 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2198.357 | 2198.357 | 2198.357 | 1 |
| records_list | cpu_ms | ms | 1240 | 1240 | 1240 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.664 | 1.664 | 1.664 | 1 |
| records_list | latency p50 | ms | 1.466 | 1.466 | 1.466 | 1 |
| records_list | latency p95 | ms | 1.571 | 1.571 | 1.571 | 1 |
| records_list | latency p99 | ms | 1.612 | 1.612 | 1.612 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 667.351 | 667.351 | 667.351 | 1 |
| schedule_add | cpu_ms | ms | 850 | 850 | 850 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 14.848 | 14.848 | 14.848 | 1 |
| schedule_add | latency p50 | ms | 1.84 | 1.84 | 1.84 | 1 |
| schedule_add | latency p95 | ms | 2.46 | 2.46 | 2.46 | 1 |
| schedule_add | latency p99 | ms | 3.02 | 3.02 | 3.02 | 1 |
| schedule_add | logical_write_bytes | bytes | 77212108 | 77212108 | 77212108 | 1 |
| schedule_add | physical_write_bytes | bytes | 83251200 | 83251200 | 83251200 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 504.511 | 504.511 | 504.511 | 1 |
| schedule_delete | cpu_ms | ms | 780 | 780 | 780 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 4.52 | 4.52 | 4.52 | 1 |
| schedule_delete | latency p50 | ms | 1.617 | 1.617 | 1.617 | 1 |
| schedule_delete | latency p95 | ms | 2.183 | 2.183 | 2.183 | 1 |
| schedule_delete | latency p99 | ms | 2.537 | 2.537 | 2.537 | 1 |
| schedule_delete | logical_write_bytes | bytes | 70476044 | 70476044 | 70476044 | 1 |
| schedule_delete | physical_write_bytes | bytes | 78659584 | 78659584 | 78659584 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 582.803 | 582.803 | 582.803 | 1 |
| schedules_list | cpu_ms | ms | 140 | 140 | 140 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.442 | 0.442 | 0.442 | 1 |
| schedules_list | latency p50 | ms | 0.339 | 0.339 | 0.339 | 1 |
| schedules_list | latency p95 | ms | 0.366 | 0.366 | 0.366 | 1 |
| schedules_list | latency p99 | ms | 0.383 | 0.383 | 0.383 | 1 |
| schedules_list | logical_write_bytes | bytes | 13331000 | 13331000 | 13331000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2757.006 | 2757.006 | 2757.006 | 1 |
| startup | data_ready max | ms | 1207.022 | 1207.022 | 1207.022 | 1 |
| startup | data_ready p50 | ms | 650.333 | 650.333 | 650.333 | 1 |
| startup | http_ready max | ms | 420.306 | 420.306 | 420.306 | 1 |
| startup | http_ready p50 | ms | 84.743 | 84.743 | 84.743 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 66410 | 66410 | 66410 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 231297024 | 231297024 | 231297024 | 1 |
