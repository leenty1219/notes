---
title: "initStereoGlobalTapButExcludeProcesses:"
path: /documentation/coreaudio/catapdescription/initstereoglobaltapbutexcludeprocesses:
url: https://developer.apple.com/documentation/coreaudio/catapdescription/initstereoglobaltapbutexcludeprocesses:
kind: method
module: Core Audio
platforms: "Mac Catalyst 15.0+, macOS 12.0+"
---

# initStereoGlobalTapButExcludeProcesses:

*Instance Method*

**Availability:** Mac Catalyst 15.0+, macOS 12.0+

```occ
- (instancetype) initStereoGlobalTapButExcludeProcesses:(NSArray<NSNumber *> *) processesObjectIDsToExcludeFromTap;
```

## Parameters

- `processesObjectIDsToExcludeFromTap`: An NSArray of NSNumbers where each NSNumber holds an AudioObjectID of the process object to exclude from the tap. All other processes that output audio will be included in the tap.

## Discussion

Mix all processes to a stereo stream except the given processes.  Mono sources will be duplicated in both right and left channels.
