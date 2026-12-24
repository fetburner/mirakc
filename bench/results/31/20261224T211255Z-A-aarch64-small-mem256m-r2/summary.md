# A (aarch64-small-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T21:12:55+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16823 | 16823 | 16823 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 173248512 | 173248512 | 173248512 | 1 |
| idle | pss | bytes | 117791744 | 117791744 | 117791744 | 1 |
| idle | rss | bytes | 119468032 | 119468032 | 119468032 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.426 | 0.426 | 0.426 | 1 |
| program_by_id | latency p50 | ms | 0.304 | 0.304 | 0.304 | 1 |
| program_by_id | latency p95 | ms | 0.336 | 0.336 | 0.336 | 1 |
| program_by_id | latency p99 | ms | 0.354 | 0.354 | 0.354 | 1 |
| program_by_id | logical_write_bytes | bytes | 1384457 | 1384457 | 1384457 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3045.44 | 3045.44 | 3045.44 | 1 |
| programs_all | cpu_ms | ms | 57940 | 57940 | 57940 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 73.268 | 73.268 | 73.268 | 1 |
| programs_all | latency p50 | ms | 54.449 | 54.449 | 54.449 | 1 |
| programs_all | latency p95 | ms | 63.262 | 63.262 | 63.262 | 1 |
| programs_all | latency p99 | ms | 65.764 | 65.764 | 65.764 | 1 |
| programs_all | logical_write_bytes | bytes | 20531723424 | 20531723424 | 20531723424 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.118 | 18.118 | 18.118 | 1 |
| programs_by_service | cpu_ms | ms | 810 | 810 | 810 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.287 | 2.287 | 2.287 | 1 |
| programs_by_service | latency p50 | ms | 0.986 | 0.986 | 0.986 | 1 |
| programs_by_service | latency p95 | ms | 1.223 | 1.223 | 1.223 | 1 |
| programs_by_service | latency p99 | ms | 1.285 | 1.285 | 1.285 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310998817 | 310998817 | 310998817 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 956.637 | 956.637 | 956.637 | 1 |
| record_by_id | cpu_ms | ms | 230 | 230 | 230 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.51 | 0.51 | 0.51 | 1 |
| record_by_id | latency p50 | ms | 0.406 | 0.406 | 0.406 | 1 |
| record_by_id | latency p95 | ms | 0.466 | 0.466 | 0.466 | 1 |
| record_by_id | latency p99 | ms | 0.482 | 0.482 | 0.482 | 1 |
| record_by_id | logical_write_bytes | bytes | 1482931 | 1482931 | 1482931 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2299.793 | 2299.793 | 2299.793 | 1 |
| records_list | cpu_ms | ms | 4890 | 4890 | 4890 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 5.789 | 5.789 | 5.789 | 1 |
| records_list | latency p50 | ms | 5.164 | 5.164 | 5.164 | 1 |
| records_list | latency p95 | ms | 5.489 | 5.489 | 5.489 | 1 |
| records_list | latency p99 | ms | 5.613 | 5.613 | 5.613 | 1 |
| records_list | logical_write_bytes | bytes | 129047888 | 129047888 | 129047888 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 192.093 | 192.093 | 192.093 | 1 |
| schedule_add | cpu_ms | ms | 2440 | 2440 | 2440 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 47.638 | 47.638 | 47.638 | 1 |
| schedule_add | latency p50 | ms | 4.975 | 4.975 | 4.975 | 1 |
| schedule_add | latency p95 | ms | 8.108 | 8.108 | 8.108 | 1 |
| schedule_add | latency p99 | ms | 8.983 | 8.983 | 8.983 | 1 |
| schedule_add | logical_write_bytes | bytes | 1003994532 | 1003994532 | 1003994532 | 1 |
| schedule_add | physical_write_bytes | bytes | 1004437504 | 1004437504 | 1004437504 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 196.985 | 196.985 | 196.985 | 1 |
| schedule_delete | cpu_ms | ms | 2460 | 2460 | 2460 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 10.101 | 10.101 | 10.101 | 1 |
| schedule_delete | latency p50 | ms | 4.826 | 4.826 | 4.826 | 1 |
| schedule_delete | latency p95 | ms | 8.054 | 8.054 | 8.054 | 1 |
| schedule_delete | latency p99 | ms | 8.955 | 8.955 | 8.955 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1010653987 | 1010653987 | 1010653987 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1012690944 | 1012690944 | 1012690944 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 217.42 | 217.42 | 217.42 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.507 | 0.507 | 0.507 | 1 |
| schedules_list | latency p50 | ms | 0.352 | 0.352 | 0.352 | 1 |
| schedules_list | latency p95 | ms | 0.385 | 0.385 | 0.385 | 1 |
| schedules_list | latency p99 | ms | 0.404 | 0.404 | 0.404 | 1 |
| schedules_list | logical_write_bytes | bytes | 14222000 | 14222000 | 14222000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2653.686 | 2653.686 | 2653.686 | 1 |
| startup | data_ready max | ms | 911.865 | 911.865 | 911.865 | 1 |
| startup | data_ready p50 | ms | 689.316 | 689.316 | 689.316 | 1 |
| startup | http_ready max | ms | 162.429 | 162.429 | 162.429 | 1 |
| startup | http_ready p50 | ms | 53.516 | 53.516 | 53.516 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 280 | 280 | 280 | 1 |
| whole_run | cpu_ms | ms | 76110 | 76110 | 76110 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 236879872 | 236879872 | 236879872 | 1 |
