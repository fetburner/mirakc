# A-prime (x86_64-small-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T20:34:27+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16584 | 16584 | 16584 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 165789696 | 165789696 | 165789696 | 1 |
| idle | pss | bytes | 110541824 | 110541824 | 110541824 | 1 |
| idle | rss | bytes | 112922624 | 112922624 | 112922624 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.365 | 0.365 | 0.365 | 1 |
| program_by_id | latency p50 | ms | 0.256 | 0.256 | 0.256 | 1 |
| program_by_id | latency p95 | ms | 0.32 | 0.32 | 0.32 | 1 |
| program_by_id | latency p99 | ms | 0.332 | 0.332 | 0.332 | 1 |
| program_by_id | logical_write_bytes | bytes | 1389531 | 1389531 | 1389531 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3480.378 | 3480.378 | 3480.378 | 1 |
| programs_all | cpu_ms | ms | 62880 | 62880 | 62880 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 76.393 | 76.393 | 76.393 | 1 |
| programs_all | latency p50 | ms | 60.954 | 60.954 | 60.954 | 1 |
| programs_all | latency p95 | ms | 69.512 | 69.512 | 69.512 | 1 |
| programs_all | latency p99 | ms | 71.926 | 71.926 | 71.926 | 1 |
| programs_all | logical_write_bytes | bytes | 20531840072 | 20531840072 | 20531840072 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.999 | 15.999 | 15.999 | 1 |
| programs_by_service | cpu_ms | ms | 810 | 810 | 810 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.622 | 1.622 | 1.622 | 1 |
| programs_by_service | latency p50 | ms | 0.994 | 0.994 | 0.994 | 1 |
| programs_by_service | latency p95 | ms | 1.103 | 1.103 | 1.103 | 1 |
| programs_by_service | latency p99 | ms | 1.221 | 1.221 | 1.221 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310847992 | 310847992 | 310847992 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 976.989 | 976.989 | 976.989 | 1 |
| record_by_id | cpu_ms | ms | 210 | 210 | 210 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.432 | 0.432 | 0.432 | 1 |
| record_by_id | latency p50 | ms | 0.368 | 0.368 | 0.368 | 1 |
| record_by_id | latency p95 | ms | 0.401 | 0.401 | 0.401 | 1 |
| record_by_id | latency p99 | ms | 0.42 | 0.42 | 0.42 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480310 | 1480310 | 1480310 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2622.905 | 2622.905 | 2622.905 | 1 |
| records_list | cpu_ms | ms | 2360 | 2360 | 2360 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 4.024 | 4.024 | 4.024 | 1 |
| records_list | latency p50 | ms | 2.513 | 2.513 | 2.513 | 1 |
| records_list | latency p95 | ms | 2.622 | 2.622 | 2.622 | 1 |
| records_list | latency p99 | ms | 2.811 | 2.811 | 2.811 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 391.648 | 391.648 | 391.648 | 1 |
| schedule_add | cpu_ms | ms | 1780 | 1780 | 1780 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 5.72 | 5.72 | 5.72 | 1 |
| schedule_add | latency p50 | ms | 2.612 | 2.612 | 2.612 | 1 |
| schedule_add | latency p95 | ms | 3.914 | 3.914 | 3.914 | 1 |
| schedule_add | latency p99 | ms | 4.182 | 4.182 | 4.182 | 1 |
| schedule_add | logical_write_bytes | bytes | 1013992624 | 1013992624 | 1013992624 | 1 |
| schedule_add | physical_write_bytes | bytes | 1014431744 | 1014431744 | 1014431744 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 373.325 | 373.325 | 373.325 | 1 |
| schedule_delete | cpu_ms | ms | 1760 | 1760 | 1760 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 5.574 | 5.574 | 5.574 | 1 |
| schedule_delete | latency p50 | ms | 2.375 | 2.375 | 2.375 | 1 |
| schedule_delete | latency p95 | ms | 3.722 | 3.722 | 3.722 | 1 |
| schedule_delete | latency p99 | ms | 3.987 | 3.987 | 3.987 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1021486501 | 1021486501 | 1021486501 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1023528960 | 1023528960 | 1023528960 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 406.131 | 406.131 | 406.131 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.467 | 0.467 | 0.467 | 1 |
| schedules_list | latency p50 | ms | 0.34 | 0.34 | 0.34 | 1 |
| schedules_list | latency p95 | ms | 0.372 | 0.372 | 0.372 | 1 |
| schedules_list | latency p99 | ms | 0.393 | 0.393 | 0.393 | 1 |
| schedules_list | logical_write_bytes | bytes | 13984000 | 13984000 | 13984000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2816.256 | 2816.256 | 2816.256 | 1 |
| startup | data_ready max | ms | 676.831 | 676.831 | 676.831 | 1 |
| startup | data_ready p50 | ms | 667.231 | 667.231 | 667.231 | 1 |
| startup | http_ready max | ms | 66.143 | 66.143 | 66.143 | 1 |
| startup | http_ready p50 | ms | 61.735 | 61.735 | 61.735 | 1 |
| whole_run | cgroup_peak | bytes | 255430656 | 255430656 | 255430656 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 310 | 310 | 310 | 1 |
| whole_run | cpu_ms | ms | 77350 | 77350 | 77350 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 197181440 | 197181440 | 197181440 | 1 |
