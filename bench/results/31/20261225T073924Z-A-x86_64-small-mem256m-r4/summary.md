# A (x86_64-small-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-25T07:39:24+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16330 | 16330 | 16330 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 172384256 | 172384256 | 172384256 | 1 |
| idle | pss | bytes | 116502528 | 116502528 | 116502528 | 1 |
| idle | rss | bytes | 118923264 | 118923264 | 118923264 | 1 |
| program_by_id | cpu_ms | ms | 50 | 50 | 50 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.395 | 0.395 | 0.395 | 1 |
| program_by_id | latency p50 | ms | 0.154 | 0.154 | 0.154 | 1 |
| program_by_id | latency p95 | ms | 0.211 | 0.211 | 0.211 | 1 |
| program_by_id | latency p99 | ms | 0.233 | 0.233 | 0.233 | 1 |
| program_by_id | logical_write_bytes | bytes | 1373218 | 1373218 | 1373218 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 6076.111 | 6076.111 | 6076.111 | 1 |
| programs_all | cpu_ms | ms | 51860 | 51860 | 51860 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 70.52 | 70.52 | 70.52 | 1 |
| programs_all | latency p50 | ms | 51.182 | 51.182 | 51.182 | 1 |
| programs_all | latency p95 | ms | 60.592 | 60.592 | 60.592 | 1 |
| programs_all | latency p99 | ms | 65.072 | 65.072 | 65.072 | 1 |
| programs_all | logical_write_bytes | bytes | 20531865872 | 20531865872 | 20531865872 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.033 | 19.033 | 19.033 | 1 |
| programs_by_service | cpu_ms | ms | 690 | 690 | 690 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 5.907 | 5.907 | 5.907 | 1 |
| programs_by_service | latency p50 | ms | 0.838 | 0.838 | 0.838 | 1 |
| programs_by_service | latency p95 | ms | 0.933 | 0.933 | 0.933 | 1 |
| programs_by_service | latency p99 | ms | 0.997 | 0.997 | 0.997 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310922568 | 310922568 | 310922568 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1158.56 | 1158.56 | 1158.56 | 1 |
| record_by_id | cpu_ms | ms | 120 | 120 | 120 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.395 | 0.395 | 0.395 | 1 |
| record_by_id | latency p50 | ms | 0.228 | 0.228 | 0.228 | 1 |
| record_by_id | latency p95 | ms | 0.27 | 0.27 | 0.27 | 1 |
| record_by_id | latency p99 | ms | 0.283 | 0.283 | 0.283 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484578 | 1484578 | 1484578 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 4186.178 | 4186.178 | 4186.178 | 1 |
| records_list | cpu_ms | ms | 4570 | 4570 | 4570 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 7.37 | 7.37 | 7.37 | 1 |
| records_list | latency p50 | ms | 5.148 | 5.148 | 5.148 | 1 |
| records_list | latency p95 | ms | 6.093 | 6.093 | 6.093 | 1 |
| records_list | latency p99 | ms | 6.905 | 6.905 | 6.905 | 1 |
| records_list | logical_write_bytes | bytes | 129047344 | 129047344 | 129047344 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 202.224 | 202.224 | 202.224 | 1 |
| schedule_add | cpu_ms | ms | 1460 | 1460 | 1460 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 75.185 | 75.185 | 75.185 | 1 |
| schedule_add | latency p50 | ms | 4.907 | 4.907 | 4.907 | 1 |
| schedule_add | latency p95 | ms | 8.089 | 8.089 | 8.089 | 1 |
| schedule_add | latency p99 | ms | 9.039 | 9.039 | 9.039 | 1 |
| schedule_add | logical_write_bytes | bytes | 995378104 | 995378104 | 995378104 | 1 |
| schedule_add | physical_write_bytes | bytes | 995880960 | 995880960 | 995880960 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 200.278 | 200.278 | 200.278 | 1 |
| schedule_delete | cpu_ms | ms | 1440 | 1440 | 1440 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 12.248 | 12.248 | 12.248 | 1 |
| schedule_delete | latency p50 | ms | 4.118 | 4.118 | 4.118 | 1 |
| schedule_delete | latency p95 | ms | 8.106 | 8.106 | 8.106 | 1 |
| schedule_delete | latency p99 | ms | 9.527 | 9.527 | 9.527 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1001892024 | 1001892024 | 1001892024 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1003978752 | 1003978752 | 1003978752 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 226.239 | 226.239 | 226.239 | 1 |
| schedules_list | cpu_ms | ms | 80 | 80 | 80 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.568 | 0.568 | 0.568 | 1 |
| schedules_list | latency p50 | ms | 0.149 | 0.149 | 0.149 | 1 |
| schedules_list | latency p95 | ms | 0.253 | 0.253 | 0.253 | 1 |
| schedules_list | latency p99 | ms | 0.279 | 0.279 | 0.279 | 1 |
| schedules_list | logical_write_bytes | bytes | 13785000 | 13785000 | 13785000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 5275.187 | 5275.187 | 5275.187 | 1 |
| startup | data_ready max | ms | 1863.348 | 1863.348 | 1863.348 | 1 |
| startup | data_ready p50 | ms | 781.675 | 781.675 | 781.675 | 1 |
| startup | http_ready max | ms | 971.535 | 971.535 | 971.535 | 1 |
| startup | http_ready p50 | ms | 252.039 | 252.039 | 252.039 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 200 | 200 | 200 | 1 |
| whole_run | cpu_ms | ms | 66810 | 66810 | 66810 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 211300352 | 211300352 | 211300352 | 1 |
