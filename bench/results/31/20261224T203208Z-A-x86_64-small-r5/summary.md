# A (x86_64-small-r5)

- binary: mirakc 4.0.0-dev.0 29aabd99b58141c4cde1f32a3e9d47c71e42865d
- started at: 2026-12-24T20:32:08+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 16584 | 16584 | 16584 | 1 |
| files | records/*.record.json | bytes | 140208 | 140208 | 140208 | 1 |
| idle | cgroup_current | bytes | 169984000 | 169984000 | 169984000 | 1 |
| idle | pss | bytes | 114208768 | 114208768 | 114208768 | 1 |
| idle | rss | bytes | 116514816 | 116514816 | 116514816 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.318 | 0.318 | 0.318 | 1 |
| program_by_id | latency p50 | ms | 0.247 | 0.247 | 0.247 | 1 |
| program_by_id | latency p95 | ms | 0.282 | 0.282 | 0.282 | 1 |
| program_by_id | latency p99 | ms | 0.298 | 0.298 | 0.298 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393408 | 1393408 | 1393408 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3679.806 | 3679.806 | 3679.806 | 1 |
| programs_all | cpu_ms | ms | 64150 | 64150 | 64150 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 78.825 | 78.825 | 78.825 | 1 |
| programs_all | latency p50 | ms | 61.361 | 61.361 | 61.361 | 1 |
| programs_all | latency p95 | ms | 71.956 | 71.956 | 71.956 | 1 |
| programs_all | latency p99 | ms | 73.419 | 73.419 | 73.419 | 1 |
| programs_all | logical_write_bytes | bytes | 20531846456 | 20531846456 | 20531846456 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.641 | 15.641 | 15.641 | 1 |
| programs_by_service | cpu_ms | ms | 840 | 840 | 840 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 6.142 | 6.142 | 6.142 | 1 |
| programs_by_service | latency p50 | ms | 1.03 | 1.03 | 1.03 | 1 |
| programs_by_service | latency p95 | ms | 1.151 | 1.151 | 1.151 | 1 |
| programs_by_service | latency p99 | ms | 1.223 | 1.223 | 1.223 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310853652 | 310853652 | 310853652 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 941.492 | 941.492 | 941.492 | 1 |
| record_by_id | cpu_ms | ms | 200 | 200 | 200 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.455 | 0.455 | 0.455 | 1 |
| record_by_id | latency p50 | ms | 0.369 | 0.369 | 0.369 | 1 |
| record_by_id | latency p95 | ms | 0.403 | 0.403 | 0.403 | 1 |
| record_by_id | latency p99 | ms | 0.42 | 0.42 | 0.42 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480466 | 1480466 | 1480466 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2601.487 | 2601.487 | 2601.487 | 1 |
| records_list | cpu_ms | ms | 6260 | 6260 | 6260 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 7.666 | 7.666 | 7.666 | 1 |
| records_list | latency p50 | ms | 6.269 | 6.269 | 6.269 | 1 |
| records_list | latency p95 | ms | 6.728 | 6.728 | 6.728 | 1 |
| records_list | latency p99 | ms | 7.153 | 7.153 | 7.153 | 1 |
| records_list | logical_write_bytes | bytes | 129048000 | 129048000 | 129048000 | 1 |
| records_list | physical_write_bytes | bytes | 303104 | 303104 | 303104 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 164.071 | 164.071 | 164.071 | 1 |
| schedule_add | cpu_ms | ms | 1780 | 1780 | 1780 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 5.586 | 5.586 | 5.586 | 1 |
| schedule_add | latency p50 | ms | 2.378 | 2.378 | 2.378 | 1 |
| schedule_add | latency p95 | ms | 4.063 | 4.063 | 4.063 | 1 |
| schedule_add | latency p99 | ms | 4.311 | 4.311 | 4.311 | 1 |
| schedule_add | logical_write_bytes | bytes | 992748281 | 992748281 | 992748281 | 1 |
| schedule_add | physical_write_bytes | bytes | 993214464 | 993214464 | 993214464 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 401.734 | 401.734 | 401.734 | 1 |
| schedule_delete | cpu_ms | ms | 1750 | 1750 | 1750 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 5.667 | 5.667 | 5.667 | 1 |
| schedule_delete | latency p50 | ms | 2.288 | 2.288 | 2.288 | 1 |
| schedule_delete | latency p95 | ms | 3.672 | 3.672 | 3.672 | 1 |
| schedule_delete | latency p99 | ms | 4.178 | 4.178 | 4.178 | 1 |
| schedule_delete | logical_write_bytes | bytes | 999548753 | 999548753 | 999548753 | 1 |
| schedule_delete | physical_write_bytes | bytes | 1001574400 | 1001574400 | 1001574400 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 434.73 | 434.73 | 434.73 | 1 |
| schedules_list | cpu_ms | ms | 140 | 140 | 140 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.419 | 0.419 | 0.419 | 1 |
| schedules_list | latency p50 | ms | 0.32 | 0.32 | 0.32 | 1 |
| schedules_list | latency p95 | ms | 0.371 | 0.371 | 0.371 | 1 |
| schedules_list | latency p99 | ms | 0.384 | 0.384 | 0.384 | 1 |
| schedules_list | logical_write_bytes | bytes | 13984000 | 13984000 | 13984000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2931.362 | 2931.362 | 2931.362 | 1 |
| startup | data_ready max | ms | 695.842 | 695.842 | 695.842 | 1 |
| startup | data_ready p50 | ms | 680.614 | 680.614 | 680.614 | 1 |
| startup | http_ready max | ms | 64.971 | 64.971 | 64.971 | 1 |
| startup | http_ready p50 | ms | 59.787 | 59.787 | 59.787 | 1 |
| whole_run | cgroup_peak | bytes | 256303104 | 256303104 | 256303104 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 310 | 310 | 310 | 1 |
| whole_run | cpu_ms | ms | 83320 | 83320 | 83320 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 197509120 | 197509120 | 197509120 | 1 |
