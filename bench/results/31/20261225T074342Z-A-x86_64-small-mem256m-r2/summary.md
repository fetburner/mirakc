# A (x86_64-small-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T07:43:43+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 13759 | 13759 | 13759 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 176603136 | 176603136 | 176603136 | 1 |
| idle | pss | bytes | 121127936 | 121127936 | 121127936 | 1 |
| idle | rss | bytes | 123559936 | 123559936 | 123559936 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.199 | 0.199 | 0.199 | 1 |
| program_by_id | latency p50 | ms | 0.108 | 0.108 | 0.108 | 1 |
| program_by_id | latency p95 | ms | 0.127 | 0.127 | 0.127 | 1 |
| program_by_id | latency p99 | ms | 0.139 | 0.139 | 0.139 | 1 |
| program_by_id | logical_write_bytes | bytes | 1373218 | 1373218 | 1373218 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8454.305 | 8454.305 | 8454.305 | 1 |
| programs_all | cpu_ms | ms | 41700 | 41700 | 41700 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 53.869 | 53.869 | 53.869 | 1 |
| programs_all | latency p50 | ms | 41.619 | 41.619 | 41.619 | 1 |
| programs_all | latency p95 | ms | 46.066 | 46.066 | 46.066 | 1 |
| programs_all | latency p99 | ms | 50.116 | 50.116 | 50.116 | 1 |
| programs_all | logical_write_bytes | bytes | 20531867024 | 20531867024 | 20531867024 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 23.621 | 23.621 | 23.621 | 1 |
| programs_by_service | cpu_ms | ms | 570 | 570 | 570 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.981 | 0.981 | 0.981 | 1 |
| programs_by_service | latency p50 | ms | 0.712 | 0.712 | 0.712 | 1 |
| programs_by_service | latency p95 | ms | 0.784 | 0.784 | 0.784 | 1 |
| programs_by_service | latency p99 | ms | 0.816 | 0.816 | 0.816 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310922568 | 310922568 | 310922568 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1361.472 | 1361.472 | 1361.472 | 1 |
| record_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.316 | 0.316 | 0.316 | 1 |
| record_by_id | latency p50 | ms | 0.172 | 0.172 | 0.172 | 1 |
| record_by_id | latency p95 | ms | 0.211 | 0.211 | 0.211 | 1 |
| record_by_id | latency p99 | ms | 0.23 | 0.23 | 0.23 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484578 | 1484578 | 1484578 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5411.239 | 5411.239 | 5411.239 | 1 |
| records_list | cpu_ms | ms | 4620 | 4620 | 4620 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 5.328 | 5.328 | 5.328 | 1 |
| records_list | latency p50 | ms | 4.307 | 4.307 | 4.307 | 1 |
| records_list | latency p95 | ms | 4.709 | 4.709 | 4.709 | 1 |
| records_list | latency p99 | ms | 4.789 | 4.789 | 4.789 | 1 |
| records_list | logical_write_bytes | bytes | 129046712 | 129046712 | 129046712 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 232.916 | 232.916 | 232.916 | 1 |
| schedule_add | cpu_ms | ms | 1420 | 1420 | 1420 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.311 | 8.311 | 8.311 | 1 |
| schedule_add | latency p50 | ms | 1.714 | 1.714 | 1.714 | 1 |
| schedule_add | latency p95 | ms | 7.814 | 7.814 | 7.814 | 1 |
| schedule_add | latency p99 | ms | 8.076 | 8.076 | 8.076 | 1 |
| schedule_add | logical_write_bytes | bytes | 987679510 | 987679510 | 987679510 | 1 |
| schedule_add | physical_write_bytes | bytes | 988147712 | 988147712 | 988147712 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 279.812 | 279.812 | 279.812 | 1 |
| schedule_delete | cpu_ms | ms | 1370 | 1370 | 1370 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 6.838 | 6.838 | 6.838 | 1 |
| schedule_delete | latency p50 | ms | 2.791 | 2.791 | 2.791 | 1 |
| schedule_delete | latency p95 | ms | 6.338 | 6.338 | 6.338 | 1 |
| schedule_delete | latency p99 | ms | 6.687 | 6.687 | 6.687 | 1 |
| schedule_delete | logical_write_bytes | bytes | 993761684 | 993761684 | 993761684 | 1 |
| schedule_delete | physical_write_bytes | bytes | 995807232 | 995807232 | 995807232 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 300.748 | 300.748 | 300.748 | 1 |
| schedules_list | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.288 | 0.288 | 0.288 | 1 |
| schedules_list | latency p50 | ms | 0.129 | 0.129 | 0.129 | 1 |
| schedules_list | latency p95 | ms | 0.161 | 0.161 | 0.161 | 1 |
| schedules_list | latency p99 | ms | 0.18 | 0.18 | 0.18 | 1 |
| schedules_list | logical_write_bytes | bytes | 11134000 | 11134000 | 11134000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 7054.581 | 7054.581 | 7054.581 | 1 |
| startup | data_ready max | ms | 414.689 | 414.689 | 414.689 | 1 |
| startup | data_ready p50 | ms | 406.586 | 406.586 | 406.586 | 1 |
| startup | http_ready max | ms | 54.487 | 54.487 | 54.487 | 1 |
| startup | http_ready p50 | ms | 47.774 | 47.774 | 47.774 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 190 | 190 | 190 | 1 |
| whole_run | cpu_ms | ms | 55100 | 55100 | 55100 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 223006720 | 223006720 | 223006720 | 1 |
