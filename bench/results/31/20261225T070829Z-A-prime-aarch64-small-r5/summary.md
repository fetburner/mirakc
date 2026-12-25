# A-prime (aarch64-small-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T07:08:29+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 13353 | 13353 | 13353 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 167723008 | 167723008 | 167723008 | 1 |
| idle | pss | bytes | 112782336 | 112782336 | 112782336 | 1 |
| idle | rss | bytes | 114458624 | 114458624 | 114458624 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.485 | 0.485 | 0.485 | 1 |
| program_by_id | latency p50 | ms | 0.307 | 0.307 | 0.307 | 1 |
| program_by_id | latency p95 | ms | 0.346 | 0.346 | 0.346 | 1 |
| program_by_id | latency p99 | ms | 0.397 | 0.397 | 0.397 | 1 |
| program_by_id | logical_write_bytes | bytes | 1377323 | 1377323 | 1377323 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 2981.457 | 2981.457 | 2981.457 | 1 |
| programs_all | cpu_ms | ms | 60640 | 60640 | 60640 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 69.307 | 69.307 | 69.307 | 1 |
| programs_all | latency p50 | ms | 57.876 | 57.876 | 57.876 | 1 |
| programs_all | latency p95 | ms | 65.623 | 65.623 | 65.623 | 1 |
| programs_all | latency p99 | ms | 67.382 | 67.382 | 67.382 | 1 |
| programs_all | logical_write_bytes | bytes | 20531737424 | 20531737424 | 20531737424 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.15 | 17.15 | 17.15 | 1 |
| programs_by_service | cpu_ms | ms | 1080 | 1080 | 1080 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 3.468 | 3.468 | 3.468 | 1 |
| programs_by_service | latency p50 | ms | 1.32 | 1.32 | 1.32 | 1 |
| programs_by_service | latency p95 | ms | 1.638 | 1.638 | 1.638 | 1 |
| programs_by_service | latency p99 | ms | 1.717 | 1.717 | 1.717 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310745848 | 310745848 | 310745848 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 756.869 | 756.869 | 756.869 | 1 |
| record_by_id | cpu_ms | ms | 250 | 250 | 250 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.628 | 0.628 | 0.628 | 1 |
| record_by_id | latency p50 | ms | 0.461 | 0.461 | 0.461 | 1 |
| record_by_id | latency p95 | ms | 0.51 | 0.51 | 0.51 | 1 |
| record_by_id | latency p99 | ms | 0.538 | 0.538 | 0.538 | 1 |
| record_by_id | logical_write_bytes | bytes | 1485275 | 1485275 | 1485275 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2074.783 | 2074.783 | 2074.783 | 1 |
| records_list | cpu_ms | ms | 1800 | 1800 | 1800 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.486 | 2.486 | 2.486 | 1 |
| records_list | latency p50 | ms | 2 | 2 | 2 | 1 |
| records_list | latency p95 | ms | 2.19 | 2.19 | 2.19 | 1 |
| records_list | latency p99 | ms | 2.261 | 2.261 | 2.261 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 488.736 | 488.736 | 488.736 | 1 |
| schedule_add | cpu_ms | ms | 2730 | 2730 | 2730 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.344 | 9.344 | 9.344 | 1 |
| schedule_add | latency p50 | ms | 4.218 | 4.218 | 4.218 | 1 |
| schedule_add | latency p95 | ms | 6.27 | 6.27 | 6.27 | 1 |
| schedule_add | latency p99 | ms | 8.987 | 8.987 | 8.987 | 1 |
| schedule_add | logical_write_bytes | bytes | 1013814891 | 1013814891 | 1013814891 | 1 |
| schedule_add | physical_write_bytes | bytes | 1014300672 | 1014300672 | 1014300672 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 228.253 | 228.253 | 228.253 | 1 |
| schedule_delete | cpu_ms | ms | 2720 | 2720 | 2720 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 12.205 | 12.205 | 12.205 | 1 |
| schedule_delete | latency p50 | ms | 3.959 | 3.959 | 3.959 | 1 |
| schedule_delete | latency p95 | ms | 6.398 | 6.398 | 6.398 | 1 |
| schedule_delete | latency p99 | ms | 8.887 | 8.887 | 8.887 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1020322007 | 1020322007 | 1020322007 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1022410752 | 1022410752 | 1022410752 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 240.651 | 240.651 | 240.651 | 1 |
| schedules_list | cpu_ms | ms | 140 | 140 | 140 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.537 | 0.537 | 0.537 | 1 |
| schedules_list | latency p50 | ms | 0.357 | 0.357 | 0.357 | 1 |
| schedules_list | latency p95 | ms | 0.416 | 0.416 | 0.416 | 1 |
| schedules_list | latency p99 | ms | 0.464 | 0.464 | 0.464 | 1 |
| schedules_list | logical_write_bytes | bytes | 10770000 | 10770000 | 10770000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2598.241 | 2598.241 | 2598.241 | 1 |
| startup | data_ready max | ms | 579.604 | 579.604 | 579.604 | 1 |
| startup | data_ready p50 | ms | 565.219 | 565.219 | 565.219 | 1 |
| startup | http_ready max | ms | 79.444 | 79.444 | 79.444 | 1 |
| startup | http_ready p50 | ms | 74.305 | 74.305 | 74.305 | 1 |
| whole_run | cgroup_peak | bytes | 290455552 | 290455552 | 290455552 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 300 | 300 | 300 | 1 |
| whole_run | cpu_ms | ms | 76510 | 76510 | 76510 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 232423424 | 232423424 | 232423424 | 1 |
