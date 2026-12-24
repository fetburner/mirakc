# A-prime (aarch64-small-r1)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T15:01:19+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 24858022 | 24858022 | 24858022 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16835 | 16835 | 16835 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 168419328 | 168419328 | 168419328 | 1 |
| idle | pss | bytes | 112081920 | 112081920 | 112081920 | 1 |
| idle | rss | bytes | 113758208 | 113758208 | 113758208 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.433 | 0.433 | 0.433 | 1 |
| program_by_id | latency p50 | ms | 0.307 | 0.307 | 0.307 | 1 |
| program_by_id | latency p95 | ms | 0.341 | 0.341 | 0.341 | 1 |
| program_by_id | latency p99 | ms | 0.362 | 0.362 | 0.362 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393834 | 1393834 | 1393834 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3021.943 | 3021.943 | 3021.943 | 1 |
| programs_all | cpu_ms | ms | 51400 | 51400 | 51400 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 66.888 | 66.888 | 66.888 | 1 |
| programs_all | latency p50 | ms | 48.762 | 48.762 | 48.762 | 1 |
| programs_all | latency p95 | ms | 54.863 | 54.863 | 54.863 | 1 |
| programs_all | latency p99 | ms | 57.767 | 57.767 | 57.767 | 1 |
| programs_all | logical_write_bytes | bytes | 18313592176 | 18313592176 | 18313592176 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 20.364 | 20.364 | 20.364 | 1 |
| programs_by_service | cpu_ms | ms | 890 | 890 | 890 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.39 | 1.39 | 1.39 | 1 |
| programs_by_service | latency p50 | ms | 1.094 | 1.094 | 1.094 | 1 |
| programs_by_service | latency p95 | ms | 1.306 | 1.306 | 1.306 | 1 |
| programs_by_service | latency p99 | ms | 1.359 | 1.359 | 1.359 | 1 |
| programs_by_service | logical_write_bytes | bytes | 277582543 | 277582543 | 277582543 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 896.751 | 896.751 | 896.751 | 1 |
| record_by_id | cpu_ms | ms | 230 | 230 | 230 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.564 | 0.564 | 0.564 | 1 |
| record_by_id | latency p50 | ms | 0.413 | 0.413 | 0.413 | 1 |
| record_by_id | latency p95 | ms | 0.483 | 0.483 | 0.483 | 1 |
| record_by_id | latency p99 | ms | 0.498 | 0.498 | 0.498 | 1 |
| record_by_id | logical_write_bytes | bytes | 1476386 | 1476386 | 1476386 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2235.616 | 2235.616 | 2235.616 | 1 |
| records_list | cpu_ms | ms | 1730 | 1730 | 1730 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.175 | 2.175 | 2.175 | 1 |
| records_list | latency p50 | ms | 1.958 | 1.958 | 1.958 | 1 |
| records_list | latency p95 | ms | 2.061 | 2.061 | 2.061 | 1 |
| records_list | latency p99 | ms | 2.113 | 2.113 | 2.113 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 505.194 | 505.194 | 505.194 | 1 |
| schedule_add | cpu_ms | ms | 2440 | 2440 | 2440 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.447 | 9.447 | 9.447 | 1 |
| schedule_add | latency p50 | ms | 3.398 | 3.398 | 3.398 | 1 |
| schedule_add | latency p95 | ms | 5.398 | 5.398 | 5.398 | 1 |
| schedule_add | latency p99 | ms | 8.854 | 8.854 | 8.854 | 1 |
| schedule_add | logical_write_bytes | bytes | 1003208742 | 1003208742 | 1003208742 | 1 |
| schedule_add | physical_write_bytes | bytes | 1003732992 | 1003732992 | 1003732992 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 279.095 | 279.095 | 279.095 | 1 |
| schedule_delete | cpu_ms | ms | 2440 | 2440 | 2440 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 10.409 | 10.409 | 10.409 | 1 |
| schedule_delete | latency p50 | ms | 2.96 | 2.96 | 2.96 | 1 |
| schedule_delete | latency p95 | ms | 5.37 | 5.37 | 5.37 | 1 |
| schedule_delete | latency p99 | ms | 8.916 | 8.916 | 8.916 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1010037383 | 1010037383 | 1010037383 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1012146176 | 1012146176 | 1012146176 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 304.676 | 304.676 | 304.676 | 1 |
| schedules_list | cpu_ms | ms | 140 | 140 | 140 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.449 | 0.449 | 0.449 | 1 |
| schedules_list | latency p50 | ms | 0.337 | 0.337 | 0.337 | 1 |
| schedules_list | latency p95 | ms | 0.364 | 0.364 | 0.364 | 1 |
| schedules_list | latency p99 | ms | 0.38 | 0.38 | 0.38 | 1 |
| schedules_list | logical_write_bytes | bytes | 14196000 | 14196000 | 14196000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2776.855 | 2776.855 | 2776.855 | 1 |
| startup | data_ready max | ms | 508.33 | 508.33 | 508.33 | 1 |
| startup | data_ready p50 | ms | 497.218 | 497.218 | 497.218 | 1 |
| startup | http_ready max | ms | 71.218 | 71.218 | 71.218 | 1 |
| startup | http_ready p50 | ms | 52.784 | 52.784 | 52.784 | 1 |
| whole_run | cgroup_peak | bytes | 264273920 | 264273920 | 264273920 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 270 | 270 | 270 | 1 |
| whole_run | cpu_ms | ms | 65330 | 65330 | 65330 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 204734464 | 204734464 | 204734464 | 1 |
