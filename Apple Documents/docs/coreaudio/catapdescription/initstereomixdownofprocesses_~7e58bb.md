---
title: "initStereoMixdownOfProcesses:"
path: /documentation/coreaudio/catapdescription/initstereomixdownofprocesses:
url: https://developer.apple.com/documentation/coreaudio/catapdescription/initstereomixdownofprocesses:
kind: method
module: Core Audio
platforms: "Mac Catalyst 15.0+, macOS 12.0+"
---

# initStereoMixdownOfProcesses:

*Instance Method*

**Availability:** Mac Catalyst 15.0+, macOS 12.0+

```occ
- (instancetype) initStereoMixdownOfProcesses:(NSArray<NSNumber *> *) processesObjectIDsToIncludeInTap;
```

## Parameters

- `processesObjectIDsToIncludeInTap`: An NSArray of NSNumbers where each NSNumber holds an AudioObjectID of the process object to include in the tap

## Discussion

Mix all given process audio streams down to stereo.  Mono sources will be duplicated in both right and left channels.
