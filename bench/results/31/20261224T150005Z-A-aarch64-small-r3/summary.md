# A (aarch64-small-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T15:00:05+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 17434 | 17434 | 17434 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 167927808 | 167927808 | 167927808 | 1 |
| idle | pss | bytes | 112729088 | 112729088 | 112729088 | 1 |
| idle | rss | bytes | 114393088 | 114393088 | 114393088 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.435 | 0.435 | 0.435 | 1 |
| program_by_id | latency p50 | ms | 0.3 | 0.3 | 0.3 | 1 |
| program_by_id | latency p95 | ms | 0.33 | 0.33 | 0.33 | 1 |
| program_by_id | latency p99 | ms | 0.341 | 0.341 | 0.341 | 1 |
| program_by_id | logical_write_bytes | bytes | 1387667 | 1387667 | 1387667 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3084.285 | 3084.285 | 3084.285 | 1 |
| programs_all | cpu_ms | ms | 55790 | 55790 | 55790 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 75.156 | 75.156 | 75.156 | 1 |
| programs_all | latency p50 | ms | 52.652 | 52.652 | 52.652 | 1 |
| programs_all | latency p95 | ms | 61.332 | 61.332 | 61.332 | 1 |
| programs_all | latency p99 | ms | 64.419 | 64.419 | 64.419 | 1 |
| programs_all | logical_write_bytes | bytes | 20531725912 | 20531725912 | 20531725912 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.74 | 18.74 | 18.74 | 1 |
| programs_by_service | cpu_ms | ms | 790 | 790 | 790 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.215 | 1.215 | 1.215 | 1 |
| programs_by_service | latency p50 | ms | 0.987 | 0.987 | 0.987 | 1 |
| programs_by_service | latency p95 | ms | 1.098 | 1.098 | 1.098 | 1 |
| programs_by_service | latency p99 | ms | 1.181 | 1.181 | 1.181 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311004065 | 311004065 | 311004065 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 977.153 | 977.153 | 977.153 | 1 |
| record_by_id | cpu_ms | ms | 200 | 200 | 200 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.511 | 0.511 | 0.511 | 1 |
| record_by_id | latency p50 | ms | 0.395 | 0.395 | 0.395 | 1 |
| record_by_id | latency p95 | ms | 0.456 | 0.456 | 0.456 | 1 |
| record_by_id | latency p99 | ms | 0.473 | 0.473 | 0.473 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477085 | 1477085 | 1477085 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2358.138 | 2358.138 | 2358.138 | 1 |
| records_list | cpu_ms | ms | 4730 | 4730 | 4730 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 5.569 | 5.569 | 5.569 | 1 |
| records_list | latency p50 | ms | 4.965 | 4.965 | 4.965 | 1 |
| records_list | latency p95 | ms | 5.212 | 5.212 | 5.212 | 1 |
| records_list | latency p99 | ms | 5.307 | 5.307 | 5.307 | 1 |
| records_list | logical_write_bytes | bytes | 129047920 | 129047920 | 129047920 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 199.955 | 199.955 | 199.955 | 1 |
| schedule_add | cpu_ms | ms | 2120 | 2120 | 2120 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.596 | 8.596 | 8.596 | 1 |
| schedule_add | latency p50 | ms | 4.094 | 4.094 | 4.094 | 1 |
| schedule_add | latency p95 | ms | 7.837 | 7.837 | 7.837 | 1 |
| schedule_add | latency p99 | ms | 8.042 | 8.042 | 8.042 | 1 |
| schedule_add | logical_write_bytes | bytes | 1001080609 | 1001080609 | 1001080609 | 1 |
| schedule_add | physical_write_bytes | bytes | 1001553920 | 1001553920 | 1001553920 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 217.079 | 217.079 | 217.079 | 1 |
| schedule_delete | cpu_ms | ms | 2080 | 2080 | 2080 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 9.33 | 9.33 | 9.33 | 1 |
| schedule_delete | latency p50 | ms | 3.965 | 3.965 | 3.965 | 1 |
| schedule_delete | latency p95 | ms | 7.755 | 7.755 | 7.755 | 1 |
| schedule_delete | latency p99 | ms | 8.203 | 8.203 | 8.203 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1008110393 | 1008110393 | 1008110393 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1010176000 | 1010176000 | 1010176000 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 243.22 | 243.22 | 243.22 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.522 | 0.522 | 0.522 | 1 |
| schedules_list | latency p50 | ms | 0.34 | 0.34 | 0.34 | 1 |
| schedules_list | latency p95 | ms | 0.374 | 0.374 | 0.374 | 1 |
| schedules_list | latency p99 | ms | 0.387 | 0.387 | 0.387 | 1 |
| schedules_list | logical_write_bytes | bytes | 14839000 | 14839000 | 14839000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2755.384 | 2755.384 | 2755.384 | 1 |
| startup | data_ready max | ms | 1342.809 | 1342.809 | 1342.809 | 1 |
| startup | data_ready p50 | ms | 698.213 | 698.213 | 698.213 | 1 |
| startup | http_ready max | ms | 570.827 | 570.827 | 570.827 | 1 |
| startup | http_ready p50 | ms | 50.841 | 50.841 | 50.841 | 1 |
| whole_run | cgroup_peak | bytes | 285065216 | 285065216 | 285065216 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 270 | 270 | 270 | 1 |
| whole_run | cpu_ms | ms | 72770 | 72770 | 72770 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 226140160 | 226140160 | 226140160 | 1 |
