---
title: "initMonoMixdownOfProcesses:"
path: /documentation/coreaudio/catapdescription/initmonomixdownofprocesses:
url: https://developer.apple.com/documentation/coreaudio/catapdescription/initmonomixdownofprocesses:
kind: method
module: Core Audio
platforms: "Mac Catalyst 15.0+, macOS 12.0+"
---

# initMonoMixdownOfProcesses:

*Instance Method*

**Availability:** Mac Catalyst 15.0+, macOS 12.0+

```occ
- (instancetype) initMonoMixdownOfProcesses:(NSArray<NSNumber *> *) processesObjectIDsToIncludeInTap;
```

## Parameters

- `processesObjectIDsToIncludeInTap`: An NSArray of NSNumbers where each NSNumber holds an AudioObjectID of the process object to include in the tap

## Discussion

Mix all given process audio streams audio to mono.
