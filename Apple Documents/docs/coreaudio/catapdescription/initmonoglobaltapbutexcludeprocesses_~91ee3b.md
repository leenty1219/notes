---
title: "initMonoGlobalTapButExcludeProcesses:"
path: /documentation/coreaudio/catapdescription/initmonoglobaltapbutexcludeprocesses:
url: https://developer.apple.com/documentation/coreaudio/catapdescription/initmonoglobaltapbutexcludeprocesses:
kind: method
module: Core Audio
platforms: "Mac Catalyst 15.0+, macOS 12.0+"
---

# initMonoGlobalTapButExcludeProcesses:

*Instance Method*

**Availability:** Mac Catalyst 15.0+, macOS 12.0+

```occ
- (instancetype) initMonoGlobalTapButExcludeProcesses:(NSArray<NSNumber *> *) processesObjectIDsToExcludeFromTap;
```

## Parameters

- `processesObjectIDsToExcludeFromTap`: An NSArray of NSNumbers where each NSNumber holds an AudioObjectID of the process object to exclude from the tap. All other processes that output audio will be included in the tap.

## Discussion

Mix all processes to a mono stream except the given processes
