---
title: "processes"
path: /documentation/coreaudio/catapdescription/processes-3cdzw
url: https://developer.apple.com/documentation/coreaudio/catapdescription/processes-3cdzw
kind: property
module: Core Audio
platforms: "Mac Catalyst 15.0+, macOS 12.0+"
---

# processes

*Instance Property*

**Availability:** Mac Catalyst 15.0+, macOS 12.0+

```occ
@property (atomic, copy, readwrite) NSArray<NSNumber *> * processes;
```

## Discussion

An NSArray of NSNumbers where each NSNumber holds the AudioObjectID of a process object to tap or exclude.
