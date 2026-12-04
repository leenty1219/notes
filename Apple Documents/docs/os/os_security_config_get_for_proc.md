---
title: "os_security_config_get_for_proc"
path: /documentation/os/os_security_config_get_for_proc
url: https://developer.apple.com/documentation/os/os_security_config_get_for_proc
kind: func
module: os
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# os_security_config_get_for_proc

*Function*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```occ
extern int os_security_config_get_for_proc(pid_t pid, os_security_config_t *config);
```

## Parameters

- `pid`: The process identifier (pid_t) of the target process.
- `config`: A pointer to an os_security_config_t variable where the resulting security configuration will be stored if the function succeeds. This parameter must not be NULL.

## Return Value

Returns 0 on success, in which case `*config` is populated, or -1 on failure.

## Discussion

Retrieves the security configuration bitmask for a target process, identified by its PID.

This function queries the kernel for the set of security properties active for the specified process.
