# A-prime (x86_64-small-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-25T07:45:28+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 13756 | 13756 | 13756 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 167931904 | 167931904 | 167931904 | 1 |
| idle | pss | bytes | 112347136 | 112347136 | 112347136 | 1 |
| idle | rss | bytes | 114839552 | 114839552 | 114839552 | 1 |
| program_by_id | cpu_ms | ms | 40 | 40 | 40 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.226 | 0.226 | 0.226 | 1 |
| program_by_id | latency p50 | ms | 0.109 | 0.109 | 0.109 | 1 |
| program_by_id | latency p95 | ms | 0.135 | 0.135 | 0.135 | 1 |
| program_by_id | latency p99 | ms | 0.15 | 0.15 | 0.15 | 1 |
| program_by_id | logical_write_bytes | bytes | 1373914 | 1373914 | 1373914 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8299.886 | 8299.886 | 8299.886 | 1 |
| programs_all | cpu_ms | ms | 40620 | 40620 | 40620 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 52.977 | 52.977 | 52.977 | 1 |
| programs_all | latency p50 | ms | 40.515 | 40.515 | 40.515 | 1 |
| programs_all | latency p95 | ms | 45.106 | 45.106 | 45.106 | 1 |
| programs_all | latency p99 | ms | 49.419 | 49.419 | 49.419 | 1 |
| programs_all | logical_write_bytes | bytes | 20531869384 | 20531869384 | 20531869384 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 24.197 | 24.197 | 24.197 | 1 |
| programs_by_service | cpu_ms | ms | 530 | 530 | 530 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.84 | 0.84 | 0.84 | 1 |
| programs_by_service | latency p50 | ms | 0.671 | 0.671 | 0.671 | 1 |
| programs_by_service | latency p95 | ms | 0.757 | 0.757 | 0.757 | 1 |
| programs_by_service | latency p99 | ms | 0.802 | 0.802 | 0.802 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310915479 | 310915479 | 310915479 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1446.171 | 1446.171 | 1446.171 | 1 |
| record_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.339 | 0.339 | 0.339 | 1 |
| record_by_id | latency p50 | ms | 0.159 | 0.159 | 0.159 | 1 |
| record_by_id | latency p95 | ms | 0.202 | 0.202 | 0.202 | 1 |
| record_by_id | latency p99 | ms | 0.227 | 0.227 | 0.227 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484569 | 1484569 | 1484569 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5889.041 | 5889.041 | 5889.041 | 1 |
| records_list | cpu_ms | ms | 1220 | 1220 | 1220 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.429 | 2.429 | 2.429 | 1 |
| records_list | latency p50 | ms | 1.35 | 1.35 | 1.35 | 1 |
| records_list | latency p95 | ms | 1.475 | 1.475 | 1.475 | 1 |
| records_list | latency p99 | ms | 1.49 | 1.49 | 1.49 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 734.257 | 734.257 | 734.257 | 1 |
| schedule_add | cpu_ms | ms | 1450 | 1450 | 1450 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 9.009 | 9.009 | 9.009 | 1 |
| schedule_add | latency p50 | ms | 1.904 | 1.904 | 1.904 | 1 |
| schedule_add | latency p95 | ms | 8.158 | 8.158 | 8.158 | 1 |
| schedule_add | latency p99 | ms | 8.526 | 8.526 | 8.526 | 1 |
| schedule_add | logical_write_bytes | bytes | 1012279995 | 1012279995 | 1012279995 | 1 |
| schedule_add | physical_write_bytes | bytes | 1012772864 | 1012772864 | 1012772864 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 262.996 | 262.996 | 262.996 | 1 |
| schedule_delete | cpu_ms | ms | 1420 | 1420 | 1420 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 7.697 | 7.697 | 7.697 | 1 |
| schedule_delete | latency p50 | ms | 3.12 | 3.12 | 3.12 | 1 |
| schedule_delete | latency p95 | ms | 6.719 | 6.719 | 6.719 | 1 |
| schedule_delete | latency p99 | ms | 7.037 | 7.037 | 7.037 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1018494752 | 1018494752 | 1018494752 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1020624896 | 1020624896 | 1020624896 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 277.577 | 277.577 | 277.577 | 1 |
| schedules_list | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.329 | 0.329 | 0.329 | 1 |
| schedules_list | latency p50 | ms | 0.141 | 0.141 | 0.141 | 1 |
| schedules_list | latency p95 | ms | 0.182 | 0.182 | 0.182 | 1 |
| schedules_list | latency p99 | ms | 0.203 | 0.203 | 0.203 | 1 |
| schedules_list | logical_write_bytes | bytes | 11131000 | 11131000 | 11131000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6268.12 | 6268.12 | 6268.12 | 1 |
| startup | data_ready max | ms | 417.484 | 417.484 | 417.484 | 1 |
| startup | data_ready p50 | ms | 411.3 | 411.3 | 411.3 | 1 |
| startup | http_ready max | ms | 63.702 | 63.702 | 63.702 | 1 |
| startup | http_ready p50 | ms | 51.726 | 51.726 | 51.726 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 190 | 190 | 190 | 1 |
| whole_run | cpu_ms | ms | 50270 | 50270 | 50270 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 220717056 | 220717056 | 220717056 | 1 |
