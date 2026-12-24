# A (aarch64-large-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T20:35:06+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1591230 | 1591230 | 1591230 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 241528832 | 241528832 | 241528832 | 1 |
| idle | pss | bytes | 114752512 | 114752512 | 114752512 | 1 |
| idle | rss | bytes | 116428800 | 116428800 | 116428800 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 1.213 | 1.213 | 1.213 | 1 |
| program_by_id | latency p50 | ms | 0.299 | 0.299 | 0.299 | 1 |
| program_by_id | latency p95 | ms | 0.336 | 0.336 | 0.336 | 1 |
| program_by_id | latency p99 | ms | 0.356 | 0.356 | 0.356 | 1 |
| program_by_id | logical_write_bytes | bytes | 1364495 | 1364495 | 1364495 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3098.282 | 3098.282 | 3098.282 | 1 |
| programs_all | cpu_ms | ms | 55060 | 55060 | 55060 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 78.192 | 78.192 | 78.192 | 1 |
| programs_all | latency p50 | ms | 52.486 | 52.486 | 52.486 | 1 |
| programs_all | latency p95 | ms | 57.783 | 57.783 | 57.783 | 1 |
| programs_all | latency p99 | ms | 60.205 | 60.205 | 60.205 | 1 |
| programs_all | logical_write_bytes | bytes | 20531746064 | 20531746064 | 20531746064 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.929 | 18.929 | 18.929 | 1 |
| programs_by_service | cpu_ms | ms | 890 | 890 | 890 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 4.929 | 4.929 | 4.929 | 1 |
| programs_by_service | latency p50 | ms | 1.098 | 1.098 | 1.098 | 1 |
| programs_by_service | latency p95 | ms | 1.201 | 1.201 | 1.201 | 1 |
| programs_by_service | latency p99 | ms | 1.283 | 1.283 | 1.283 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311068411 | 311068411 | 311068411 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 883.393 | 883.393 | 883.393 | 1 |
| record_by_id | cpu_ms | ms | 270 | 270 | 270 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 1.124 | 1.124 | 1.124 | 1 |
| record_by_id | latency p50 | ms | 0.577 | 0.577 | 0.577 | 1 |
| record_by_id | latency p95 | ms | 0.717 | 0.717 | 0.717 | 1 |
| record_by_id | latency p99 | ms | 0.792 | 0.792 | 0.792 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474304 | 1474304 | 1474304 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 1701.715 | 1701.715 | 1701.715 | 1 |
| records_list | cpu_ms | ms | 547690 | 547690 | 547690 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1882.278 | 1882.278 | 1882.278 | 1 |
| records_list | latency p50 | ms | 1132.355 | 1132.355 | 1132.355 | 1 |
| records_list | latency p95 | ms | 1609.816 | 1609.816 | 1609.816 | 1 |
| records_list | latency p99 | ms | 1746.865 | 1746.865 | 1746.865 | 1 |
| records_list | logical_write_bytes | bytes | 12853724752 | 12853724752 | 12853724752 | 1 |
| records_list | physical_write_bytes | bytes | 30711808 | 30711808 | 30711808 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 0.905 | 0.905 | 0.905 | 1 |
| schedule_add | cpu_ms | ms | 4750 | 4750 | 4750 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 16.922 | 16.922 | 16.922 | 1 |
| schedule_add | latency p50 | ms | 11.87 | 11.87 | 11.87 | 1 |
| schedule_add | latency p95 | ms | 15.107 | 15.107 | 15.107 | 1 |
| schedule_add | latency p99 | ms | 15.995 | 15.995 | 15.995 | 1 |
| schedule_add | logical_write_bytes | bytes | 2575443701 | 2575443701 | 2575443701 | 1 |
| schedule_add | physical_write_bytes | bytes | 2575937536 | 2575937536 | 2575937536 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 85.136 | 85.136 | 85.136 | 1 |
| schedule_delete | cpu_ms | ms | 4950 | 4950 | 4950 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 16.213 | 16.213 | 16.213 | 1 |
| schedule_delete | latency p50 | ms | 11.068 | 11.068 | 11.068 | 1 |
| schedule_delete | latency p95 | ms | 14.943 | 14.943 | 14.943 | 1 |
| schedule_delete | latency p99 | ms | 15.157 | 15.157 | 15.157 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2739663107 | 2739663107 | 2739663107 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2741747712 | 2741747712 | 2741747712 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 89.466 | 89.466 | 89.466 | 1 |
| schedules_list | cpu_ms | ms | 3360 | 3360 | 3360 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 4.146 | 4.146 | 4.146 | 1 |
| schedules_list | latency p50 | ms | 3.724 | 3.724 | 3.724 | 1 |
| schedules_list | latency p95 | ms | 3.807 | 3.807 | 3.807 | 1 |
| schedules_list | latency p99 | ms | 3.871 | 3.871 | 3.871 | 1 |
| schedules_list | logical_write_bytes | bytes | 1271352000 | 1271352000 | 1271352000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 266.21 | 266.21 | 266.21 | 1 |
| startup | data_ready max | ms | 5344.517 | 5344.517 | 5344.517 | 1 |
| startup | data_ready p50 | ms | 4773.025 | 4773.025 | 4773.025 | 1 |
| startup | http_ready max | ms | 438.092 | 438.092 | 438.092 | 1 |
| startup | http_ready p50 | ms | 71.761 | 71.761 | 71.761 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 260 | 260 | 260 | 1 |
| whole_run | cpu_ms | ms | 679380 | 679380 | 679380 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 245571584 | 245571584 | 245571584 | 1 |
