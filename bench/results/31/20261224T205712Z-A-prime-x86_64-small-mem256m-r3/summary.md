# A-prime (x86_64-small-mem256m-r3)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T20:57:12+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 14887 | 14887 | 14887 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 169504768 | 169504768 | 169504768 | 1 |
| idle | pss | bytes | 114402304 | 114402304 | 114402304 | 1 |
| idle | rss | bytes | 116916224 | 116916224 | 116916224 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.374 | 0.374 | 0.374 | 1 |
| program_by_id | latency p50 | ms | 0.11 | 0.11 | 0.11 | 1 |
| program_by_id | latency p95 | ms | 0.14 | 0.14 | 0.14 | 1 |
| program_by_id | latency p99 | ms | 0.163 | 0.163 | 0.163 | 1 |
| program_by_id | logical_write_bytes | bytes | 1384457 | 1384457 | 1384457 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8144.075 | 8144.075 | 8144.075 | 1 |
| programs_all | cpu_ms | ms | 51900 | 51900 | 51900 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 65.68 | 65.68 | 65.68 | 1 |
| programs_all | latency p50 | ms | 51.061 | 51.061 | 51.061 | 1 |
| programs_all | latency p95 | ms | 60.369 | 60.369 | 60.369 | 1 |
| programs_all | latency p99 | ms | 62.432 | 62.432 | 62.432 | 1 |
| programs_all | logical_write_bytes | bytes | 20531871384 | 20531871384 | 20531871384 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.884 | 18.884 | 18.884 | 1 |
| programs_by_service | cpu_ms | ms | 610 | 610 | 610 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.711 | 2.711 | 2.711 | 1 |
| programs_by_service | latency p50 | ms | 0.727 | 0.727 | 0.727 | 1 |
| programs_by_service | latency p95 | ms | 0.836 | 0.836 | 0.836 | 1 |
| programs_by_service | latency p99 | ms | 0.881 | 0.881 | 0.881 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310998841 | 310998841 | 310998841 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1330.764 | 1330.764 | 1330.764 | 1 |
| record_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.297 | 0.297 | 0.297 | 1 |
| record_by_id | latency p50 | ms | 0.165 | 0.165 | 0.165 | 1 |
| record_by_id | latency p95 | ms | 0.205 | 0.205 | 0.205 | 1 |
| record_by_id | latency p99 | ms | 0.224 | 0.224 | 0.224 | 1 |
| record_by_id | logical_write_bytes | bytes | 1482931 | 1482931 | 1482931 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5497.852 | 5497.852 | 5497.852 | 1 |
| records_list | cpu_ms | ms | 1220 | 1220 | 1220 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.636 | 1.636 | 1.636 | 1 |
| records_list | latency p50 | ms | 1.375 | 1.375 | 1.375 | 1 |
| records_list | latency p95 | ms | 1.419 | 1.419 | 1.419 | 1 |
| records_list | latency p99 | ms | 1.452 | 1.452 | 1.452 | 1 |
| records_list | logical_write_bytes | bytes | 128256000 | 128256000 | 128256000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 721.213 | 721.213 | 721.213 | 1 |
| schedule_add | cpu_ms | ms | 1480 | 1480 | 1480 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.763 | 8.763 | 8.763 | 1 |
| schedule_add | latency p50 | ms | 2.165 | 2.165 | 2.165 | 1 |
| schedule_add | latency p95 | ms | 8.102 | 8.102 | 8.102 | 1 |
| schedule_add | latency p99 | ms | 8.504 | 8.504 | 8.504 | 1 |
| schedule_add | logical_write_bytes | bytes | 1002757587 | 1002757587 | 1002757587 | 1 |
| schedule_add | physical_write_bytes | bytes | 1003327488 | 1003327488 | 1003327488 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 259.904 | 259.904 | 259.904 | 1 |
| schedule_delete | cpu_ms | ms | 1400 | 1400 | 1400 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 7.169 | 7.169 | 7.169 | 1 |
| schedule_delete | latency p50 | ms | 3.177 | 3.177 | 3.177 | 1 |
| schedule_delete | latency p95 | ms | 6.55 | 6.55 | 6.55 | 1 |
| schedule_delete | latency p99 | ms | 6.87 | 6.87 | 6.87 | 1 |
| schedule_delete | logical_write_bytes | bytes | 1009153387 | 1009153387 | 1009153387 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1011331072 | 1011331072 | 1011331072 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 279.831 | 279.831 | 279.831 | 1 |
| schedules_list | cpu_ms | ms | 60 | 60 | 60 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.395 | 0.395 | 0.395 | 1 |
| schedules_list | latency p50 | ms | 0.131 | 0.131 | 0.131 | 1 |
| schedules_list | latency p95 | ms | 0.168 | 0.168 | 0.168 | 1 |
| schedules_list | latency p99 | ms | 0.201 | 0.201 | 0.201 | 1 |
| schedules_list | logical_write_bytes | bytes | 12265000 | 12265000 | 12265000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6901.836 | 6901.836 | 6901.836 | 1 |
| startup | data_ready max | ms | 458.317 | 458.317 | 458.317 | 1 |
| startup | data_ready p50 | ms | 447.375 | 447.375 | 447.375 | 1 |
| startup | http_ready max | ms | 77.558 | 77.558 | 77.558 | 1 |
| startup | http_ready p50 | ms | 67.307 | 67.307 | 67.307 | 1 |
| whole_run | cgroup_peak | bytes | 257449984 | 257449984 | 257449984 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 190 | 190 | 190 | 1 |
| whole_run | cpu_ms | ms | 62730 | 62730 | 62730 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 199524352 | 199524352 | 199524352 | 1 |
