# A-prime (x86_64-large-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T19:48:12+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1623528 | 1623528 | 1623528 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 282263552 | 282263552 | 282263552 | 1 |
| idle | pss | bytes | 140496896 | 140496896 | 140496896 | 1 |
| idle | rss | bytes | 142790656 | 142790656 | 142790656 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.763 | 0.763 | 0.763 | 1 |
| program_by_id | latency p50 | ms | 0.249 | 0.249 | 0.249 | 1 |
| program_by_id | latency p95 | ms | 0.284 | 0.284 | 0.284 | 1 |
| program_by_id | latency p99 | ms | 0.308 | 0.308 | 0.308 | 1 |
| program_by_id | logical_write_bytes | bytes | 1373218 | 1373218 | 1373218 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3643.687 | 3643.687 | 3643.687 | 1 |
| programs_all | cpu_ms | ms | 60760 | 60760 | 60760 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 85.808 | 85.808 | 85.808 | 1 |
| programs_all | latency p50 | ms | 59.56 | 59.56 | 59.56 | 1 |
| programs_all | latency p95 | ms | 68.333 | 68.333 | 68.333 | 1 |
| programs_all | latency p99 | ms | 72.472 | 72.472 | 72.472 | 1 |
| programs_all | logical_write_bytes | bytes | 20531865856 | 20531865856 | 20531865856 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 16.256 | 16.256 | 16.256 | 1 |
| programs_by_service | cpu_ms | ms | 830 | 830 | 830 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 3.808 | 3.808 | 3.808 | 1 |
| programs_by_service | latency p50 | ms | 1.01 | 1.01 | 1.01 | 1 |
| programs_by_service | latency p95 | ms | 1.137 | 1.137 | 1.137 | 1 |
| programs_by_service | latency p99 | ms | 1.193 | 1.193 | 1.193 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310922568 | 310922568 | 310922568 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 958.824 | 958.824 | 958.824 | 1 |
| record_by_id | cpu_ms | ms | 190 | 190 | 190 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.441 | 0.441 | 0.441 | 1 |
| record_by_id | latency p50 | ms | 0.356 | 0.356 | 0.356 | 1 |
| record_by_id | latency p95 | ms | 0.4 | 0.4 | 0.4 | 1 |
| record_by_id | latency p99 | ms | 0.411 | 0.411 | 0.411 | 1 |
| record_by_id | logical_write_bytes | bytes | 1473548 | 1473548 | 1473548 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2643.936 | 2643.936 | 2643.936 | 1 |
| records_list | cpu_ms | ms | 215720 | 215720 | 215720 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 246.902 | 246.902 | 246.902 | 1 |
| records_list | latency p50 | ms | 215.768 | 215.768 | 215.768 | 1 |
| records_list | latency p95 | ms | 219.587 | 219.587 | 219.587 | 1 |
| records_list | latency p99 | ms | 223.399 | 223.399 | 223.399 | 1 |
| records_list | logical_write_bytes | bytes | 12773830000 | 12773830000 | 12773830000 | 1 |
| records_list | physical_write_bytes | bytes | 30216192 | 30216192 | 30216192 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 4.625 | 4.625 | 4.625 | 1 |
| schedule_add | cpu_ms | ms | 4050 | 4050 | 4050 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 32.235 | 32.235 | 32.235 | 1 |
| schedule_add | latency p50 | ms | 5.395 | 5.395 | 5.395 | 1 |
| schedule_add | latency p95 | ms | 13.635 | 13.635 | 13.635 | 1 |
| schedule_add | latency p99 | ms | 27.064 | 27.064 | 27.064 | 1 |
| schedule_add | logical_write_bytes | bytes | 2606414171 | 2606414171 | 2606414171 | 1 |
| schedule_add | physical_write_bytes | bytes | 2606891008 | 2606891008 | 2606891008 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 158.888 | 158.888 | 158.888 | 1 |
| schedule_delete | cpu_ms | ms | 4220 | 4220 | 4220 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 34.757 | 34.757 | 34.757 | 1 |
| schedule_delete | latency p50 | ms | 5.274 | 5.274 | 5.274 | 1 |
| schedule_delete | latency p95 | ms | 12.628 | 12.628 | 12.628 | 1 |
| schedule_delete | latency p99 | ms | 26.838 | 26.838 | 26.838 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2773686444 | 2773686444 | 2773686444 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2775748608 | 2775748608 | 2775748608 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 164.7 | 164.7 | 164.7 | 1 |
| schedules_list | cpu_ms | ms | 3610 | 3610 | 3610 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 4.835 | 4.835 | 4.835 | 1 |
| schedules_list | latency p50 | ms | 3.943 | 3.943 | 3.943 | 1 |
| schedules_list | latency p95 | ms | 4.12 | 4.12 | 4.12 | 1 |
| schedules_list | latency p99 | ms | 4.447 | 4.447 | 4.447 | 1 |
| schedules_list | logical_write_bytes | bytes | 1304026000 | 1304026000 | 1304026000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 250.58 | 250.58 | 250.58 | 1 |
| startup | data_ready max | ms | 4345.49 | 4345.49 | 4345.49 | 1 |
| startup | data_ready p50 | ms | 4303.546 | 4303.546 | 4303.546 | 1 |
| startup | http_ready max | ms | 65.685 | 65.685 | 65.685 | 1 |
| startup | http_ready p50 | ms | 62.895 | 62.895 | 62.895 | 1 |
| whole_run | cgroup_peak | bytes | 418525184 | 418525184 | 418525184 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 300 | 300 | 300 | 1 |
| whole_run | cpu_ms | ms | 321260 | 321260 | 321260 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 273281024 | 273281024 | 273281024 | 1 |
