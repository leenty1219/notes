---
title: "OS_LOG_TYPE_ERROR"
path: /documentation/os/os_log_type_t/os_log_type_error
url: https://developer.apple.com/documentation/os/os_log_type_t/os_log_type_error
kind: case
module: os
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# OS_LOG_TYPE_ERROR

*Enumeration Case*

The error log level.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
OS_LOG_TYPE_ERROR
```

## Discussion

Logging a message of this type is equivalent to calling the [`os_log_error`](../os_log_error.md) function. Use this log level to report process-level errors.

Error-level messages are always saved in the data store. They remain there until a storage quota is exceeded, at which point, the oldest messages are purged. If an activity object exists, logging at this level captures information for the entire process chain.
