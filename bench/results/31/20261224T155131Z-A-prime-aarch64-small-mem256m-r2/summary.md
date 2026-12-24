# A-prime (aarch64-small-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T15:51:31+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16885 | 16885 | 16885 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 173002752 | 173002752 | 173002752 | 1 |
| idle | pss | bytes | 118041600 | 118041600 | 118041600 | 1 |
| idle | rss | bytes | 119717888 | 119717888 | 119717888 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.374 | 0.374 | 0.374 | 1 |
| program_by_id | latency p50 | ms | 0.304 | 0.304 | 0.304 | 1 |
| program_by_id | latency p95 | ms | 0.335 | 0.335 | 0.335 | 1 |
| program_by_id | latency p99 | ms | 0.347 | 0.347 | 0.347 | 1 |
| program_by_id | logical_write_bytes | bytes | 1385868 | 1385868 | 1385868 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3029.178 | 3029.178 | 3029.178 | 1 |
| programs_all | cpu_ms | ms | 56890 | 56890 | 56890 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 68.606 | 68.606 | 68.606 | 1 |
| programs_all | latency p50 | ms | 53.636 | 53.636 | 53.636 | 1 |
| programs_all | latency p95 | ms | 61.931 | 61.931 | 61.931 | 1 |
| programs_all | latency p99 | ms | 64.842 | 64.842 | 64.842 | 1 |
| programs_all | logical_write_bytes | bytes | 20531748808 | 20531748808 | 20531748808 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.414 | 18.414 | 18.414 | 1 |
| programs_by_service | cpu_ms | ms | 980 | 980 | 980 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.645 | 1.645 | 1.645 | 1 |
| programs_by_service | latency p50 | ms | 1.213 | 1.213 | 1.213 | 1 |
| programs_by_service | latency p95 | ms | 1.407 | 1.407 | 1.407 | 1 |
| programs_by_service | latency p99 | ms | 1.473 | 1.473 | 1.473 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311216816 | 311216816 | 311216816 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 819.871 | 819.871 | 819.871 | 1 |
| record_by_id | cpu_ms | ms | 230 | 230 | 230 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.597 | 0.597 | 0.597 | 1 |
| record_by_id | latency p50 | ms | 0.407 | 0.407 | 0.407 | 1 |
| record_by_id | latency p95 | ms | 0.487 | 0.487 | 0.487 | 1 |
| record_by_id | latency p99 | ms | 0.501 | 0.501 | 0.501 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477959 | 1477959 | 1477959 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2268.595 | 2268.595 | 2268.595 | 1 |
| records_list | cpu_ms | ms | 1730 | 1730 | 1730 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.187 | 2.187 | 2.187 | 1 |
| records_list | latency p50 | ms | 1.941 | 1.941 | 1.941 | 1 |
| records_list | latency p95 | ms | 2.075 | 2.075 | 2.075 | 1 |
| records_list | latency p99 | ms | 2.118 | 2.118 | 2.118 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 508.554 | 508.554 | 508.554 | 1 |
| schedule_add | cpu_ms | ms | 2270 | 2270 | 2270 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 81.042 | 81.042 | 81.042 | 1 |
| schedule_add | latency p50 | ms | 4.876 | 4.876 | 4.876 | 1 |
| schedule_add | latency p95 | ms | 8.045 | 8.045 | 8.045 | 1 |
| schedule_add | latency p99 | ms | 8.979 | 8.979 | 8.979 | 1 |
| schedule_add | logical_write_bytes | bytes | 990809993 | 990809993 | 990809993 | 1 |
| schedule_add | physical_write_bytes | bytes | 991268864 | 991268864 | 991268864 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 199.094 | 199.094 | 199.094 | 1 |
| schedule_delete | cpu_ms | ms | 2260 | 2260 | 2260 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 10.473 | 10.473 | 10.473 | 1 |
| schedule_delete | latency p50 | ms | 4.039 | 4.039 | 4.039 | 1 |
| schedule_delete | latency p95 | ms | 8.006 | 8.006 | 8.006 | 1 |
| schedule_delete | latency p99 | ms | 8.54 | 8.54 | 8.54 | 1 |
| schedule_delete | logical_write_bytes | bytes | 997762942 | 997762942 | 997762942 | 1 |
| schedule_delete | physical_write_bytes | bytes | 999788544 | 999788544 | 999788544 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 221.553 | 221.553 | 221.553 | 1 |
| schedules_list | cpu_ms | ms | 140 | 140 | 140 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.399 | 0.399 | 0.399 | 1 |
| schedules_list | latency p50 | ms | 0.342 | 0.342 | 0.342 | 1 |
| schedules_list | latency p95 | ms | 0.37 | 0.37 | 0.37 | 1 |
| schedules_list | latency p99 | ms | 0.381 | 0.381 | 0.381 | 1 |
| schedules_list | logical_write_bytes | bytes | 14304000 | 14304000 | 14304000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2731.449 | 2731.449 | 2731.449 | 1 |
| startup | data_ready max | ms | 1199.697 | 1199.697 | 1199.697 | 1 |
| startup | data_ready p50 | ms | 622.009 | 622.009 | 622.009 | 1 |
| startup | http_ready max | ms | 354.96 | 354.96 | 354.96 | 1 |
| startup | http_ready p50 | ms | 115.758 | 115.758 | 115.758 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 260 | 260 | 260 | 1 |
| whole_run | cpu_ms | ms | 71380 | 71380 | 71380 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 238039040 | 238039040 | 238039040 | 1 |
