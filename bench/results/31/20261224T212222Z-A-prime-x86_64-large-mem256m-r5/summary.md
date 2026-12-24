# A-prime (x86_64-large-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 927c299243cb2f53c68c4d4fd73202b29775b42a
- started at: 2026-12-24T21:22:22+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/schedules.v1.json | bytes | 1605094 | 1605094 | 1605094 | 1 |
| files | records/*.record.json | bytes | 13955953 | 13955953 | 13955953 | 1 |
| idle | cgroup_current | bytes | 243470336 | 243470336 | 243470336 | 1 |
| idle | pss | bytes | 160963584 | 160963584 | 160963584 | 1 |
| idle | rss | bytes | 163274752 | 163274752 | 163274752 | 1 |
| program_by_id | cpu_ms | ms | 130 | 130 | 130 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.988 | 0.988 | 0.988 | 1 |
| program_by_id | latency p50 | ms | 0.299 | 0.299 | 0.299 | 1 |
| program_by_id | latency p95 | ms | 0.329 | 0.329 | 0.329 | 1 |
| program_by_id | latency p99 | ms | 0.344 | 0.344 | 0.344 | 1 |
| program_by_id | logical_write_bytes | bytes | 1370455 | 1370455 | 1370455 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3063.381 | 3063.381 | 3063.381 | 1 |
| programs_all | cpu_ms | ms | 57260 | 57260 | 57260 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 73.923 | 73.923 | 73.923 | 1 |
| programs_all | latency p50 | ms | 56.857 | 56.857 | 56.857 | 1 |
| programs_all | latency p95 | ms | 60.664 | 60.664 | 60.664 | 1 |
| programs_all | latency p99 | ms | 63.411 | 63.411 | 63.411 | 1 |
| programs_all | logical_write_bytes | bytes | 20531817160 | 20531817160 | 20531817160 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 17.426 | 17.426 | 17.426 | 1 |
| programs_by_service | cpu_ms | ms | 750 | 750 | 750 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.425 | 1.425 | 1.425 | 1 |
| programs_by_service | latency p50 | ms | 0.932 | 0.932 | 0.932 | 1 |
| programs_by_service | latency p95 | ms | 1.02 | 1.02 | 1.02 | 1 |
| programs_by_service | latency p99 | ms | 1.068 | 1.068 | 1.068 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310952618 | 310952618 | 310952618 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1046.274 | 1046.274 | 1046.274 | 1 |
| record_by_id | cpu_ms | ms | 240 | 240 | 240 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 1.638 | 1.638 | 1.638 | 1 |
| record_by_id | latency p50 | ms | 0.496 | 0.496 | 0.496 | 1 |
| record_by_id | latency p95 | ms | 0.567 | 0.567 | 0.567 | 1 |
| record_by_id | latency p99 | ms | 0.613 | 0.613 | 0.613 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474405 | 1474405 | 1474405 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 1928.373 | 1928.373 | 1928.373 | 1 |
| records_list | cpu_ms | ms | 742060 | 742060 | 742060 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 32655.941 | 32655.941 | 32655.941 | 1 |
| records_list | latency p50 | ms | 1874.681 | 1874.681 | 1874.681 | 1 |
| records_list | latency p95 | ms | 1962.328 | 1962.328 | 1962.328 | 1 |
| records_list | latency p99 | ms | 7726.022 | 7726.022 | 7726.022 | 1 |
| records_list | logical_write_bytes | bytes | 12773830576 | 12773830576 | 12773830576 | 1 |
| records_list | physical_write_bytes | bytes | 35344384 | 35344384 | 35344384 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 0.477 | 0.477 | 0.477 | 1 |
| schedule_add | cpu_ms | ms | 4260 | 4260 | 4260 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 31.324 | 31.324 | 31.324 | 1 |
| schedule_add | latency p50 | ms | 5.513 | 5.513 | 5.513 | 1 |
| schedule_add | latency p95 | ms | 12.027 | 12.027 | 12.027 | 1 |
| schedule_add | latency p99 | ms | 27.245 | 27.245 | 27.245 | 1 |
| schedule_add | logical_write_bytes | bytes | 2596393729 | 2596393729 | 2596393729 | 1 |
| schedule_add | physical_write_bytes | bytes | 2596835328 | 2596835328 | 2596835328 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 159.782 | 159.782 | 159.782 | 1 |
| schedule_delete | cpu_ms | ms | 4510 | 4510 | 4510 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 29.162 | 29.162 | 29.162 | 1 |
| schedule_delete | latency p50 | ms | 5.398 | 5.398 | 5.398 | 1 |
| schedule_delete | latency p95 | ms | 11.123 | 11.123 | 11.123 | 1 |
| schedule_delete | latency p99 | ms | 23.373 | 23.373 | 23.373 | 1 |
| schedule_delete | logical_write_bytes | bytes | 2762031063 | 2762031063 | 2762031063 | 1 |
| schedule_delete | physical_write_bytes | bytes | 2764070912 | 2764070912 | 2764070912 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 165.06 | 165.06 | 165.06 | 1 |
| schedules_list | cpu_ms | ms | 3430 | 3430 | 3430 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 6.287 | 6.287 | 6.287 | 1 |
| schedules_list | latency p50 | ms | 3.749 | 3.749 | 3.749 | 1 |
| schedules_list | latency p95 | ms | 4.016 | 4.016 | 4.016 | 1 |
| schedules_list | latency p99 | ms | 4.352 | 4.352 | 4.352 | 1 |
| schedules_list | logical_write_bytes | bytes | 1285758000 | 1285758000 | 1285758000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 262.408 | 262.408 | 262.408 | 1 |
| startup | data_ready max | ms | 4242.017 | 4242.017 | 4242.017 | 1 |
| startup | data_ready p50 | ms | 4197.304 | 4197.304 | 4197.304 | 1 |
| startup | http_ready max | ms | 66.944 | 66.944 | 66.944 | 1 |
| startup | http_ready p50 | ms | 55.102 | 55.102 | 55.102 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 310 | 310 | 310 | 1 |
| whole_run | cpu_ms | ms | 885900 | 885900 | 885900 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 264077312 | 264077312 | 264077312 | 1 |
