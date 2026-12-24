# A (aarch64-small-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T21:08:14+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16884 | 16884 | 16884 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 167002112 | 167002112 | 167002112 | 1 |
| idle | pss | bytes | 112139264 | 112139264 | 112139264 | 1 |
| idle | rss | bytes | 113815552 | 113815552 | 113815552 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.384 | 0.384 | 0.384 | 1 |
| program_by_id | latency p50 | ms | 0.289 | 0.289 | 0.289 | 1 |
| program_by_id | latency p95 | ms | 0.32 | 0.32 | 0.32 | 1 |
| program_by_id | latency p99 | ms | 0.337 | 0.337 | 0.337 | 1 |
| program_by_id | logical_write_bytes | bytes | 1384457 | 1384457 | 1384457 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3194.602 | 3194.602 | 3194.602 | 1 |
| programs_all | cpu_ms | ms | 57260 | 57260 | 57260 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 69.283 | 69.283 | 69.283 | 1 |
| programs_all | latency p50 | ms | 55.043 | 55.043 | 55.043 | 1 |
| programs_all | latency p95 | ms | 61.49 | 61.49 | 61.49 | 1 |
| programs_all | latency p99 | ms | 65.348 | 65.348 | 65.348 | 1 |
| programs_all | logical_write_bytes | bytes | 20531753088 | 20531753088 | 20531753088 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.042 | 18.042 | 18.042 | 1 |
| programs_by_service | cpu_ms | ms | 850 | 850 | 850 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 4.561 | 4.561 | 4.561 | 1 |
| programs_by_service | latency p50 | ms | 1.052 | 1.052 | 1.052 | 1 |
| programs_by_service | latency p95 | ms | 1.196 | 1.196 | 1.196 | 1 |
| programs_by_service | latency p99 | ms | 1.257 | 1.257 | 1.257 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310998817 | 310998817 | 310998817 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 920.874 | 920.874 | 920.874 | 1 |
| record_by_id | cpu_ms | ms | 230 | 230 | 230 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.62 | 0.62 | 0.62 | 1 |
| record_by_id | latency p50 | ms | 0.408 | 0.408 | 0.408 | 1 |
| record_by_id | latency p95 | ms | 0.474 | 0.474 | 0.474 | 1 |
| record_by_id | latency p99 | ms | 0.497 | 0.497 | 0.497 | 1 |
| record_by_id | logical_write_bytes | bytes | 1482891 | 1482891 | 1482891 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2278.233 | 2278.233 | 2278.233 | 1 |
| records_list | cpu_ms | ms | 4790 | 4790 | 4790 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 5.967 | 5.967 | 5.967 | 1 |
| records_list | latency p50 | ms | 5.043 | 5.043 | 5.043 | 1 |
| records_list | latency p95 | ms | 5.309 | 5.309 | 5.309 | 1 |
| records_list | latency p99 | ms | 5.444 | 5.444 | 5.444 | 1 |
| records_list | logical_write_bytes | bytes | 129047672 | 129047672 | 129047672 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 196.682 | 196.682 | 196.682 | 1 |
| schedule_add | cpu_ms | ms | 2190 | 2190 | 2190 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.801 | 8.801 | 8.801 | 1 |
| schedule_add | latency p50 | ms | 4.071 | 4.071 | 4.071 | 1 |
| schedule_add | latency p95 | ms | 8.004 | 8.004 | 8.004 | 1 |
| schedule_add | latency p99 | ms | 8.14 | 8.14 | 8.14 | 1 |
| schedule_add | logical_write_bytes | bytes | 991931168 | 991931168 | 991931168 | 1 |
| schedule_add | physical_write_bytes | bytes | 992448512 | 992448512 | 992448512 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 215.543 | 215.543 | 215.543 | 1 |
| schedule_delete | cpu_ms | ms | 2220 | 2220 | 2220 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 9.532 | 9.532 | 9.532 | 1 |
| schedule_delete | latency p50 | ms | 3.977 | 3.977 | 3.977 | 1 |
| schedule_delete | latency p95 | ms | 7.999 | 7.999 | 7.999 | 1 |
| schedule_delete | latency p99 | ms | 8.23 | 8.23 | 8.23 | 1 |
| schedule_delete | logical_write_bytes | bytes | 998347703 | 998347703 | 998347703 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1000448000 | 1000448000 | 1000448000 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 227.989 | 227.989 | 227.989 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.448 | 0.448 | 0.448 | 1 |
| schedules_list | latency p50 | ms | 0.347 | 0.347 | 0.347 | 1 |
| schedules_list | latency p95 | ms | 0.382 | 0.382 | 0.382 | 1 |
| schedules_list | latency p99 | ms | 0.4 | 0.4 | 0.4 | 1 |
| schedules_list | logical_write_bytes | bytes | 14307000 | 14307000 | 14307000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2704.424 | 2704.424 | 2704.424 | 1 |
| startup | data_ready max | ms | 1393.329 | 1393.329 | 1393.329 | 1 |
| startup | data_ready p50 | ms | 681.94 | 681.94 | 681.94 | 1 |
| startup | http_ready max | ms | 729.83 | 729.83 | 729.83 | 1 |
| startup | http_ready p50 | ms | 51.637 | 51.637 | 51.637 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 270 | 270 | 270 | 1 |
| whole_run | cpu_ms | ms | 74880 | 74880 | 74880 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 236134400 | 236134400 | 236134400 | 1 |
