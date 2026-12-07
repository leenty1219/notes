---
title: "initExcludingProcesses:andDeviceUID:withStream:"
path: /documentation/coreaudio/catapdescription/initexcludingprocesses:anddeviceuid:withstream:
url: https://developer.apple.com/documentation/coreaudio/catapdescription/initexcludingprocesses:anddeviceuid:withstream:
kind: method
module: Core Audio
platforms: "Mac Catalyst 15.0+, macOS 12.0+"
---

# initExcludingProcesses:andDeviceUID:withStream:

*Instance Method*

**Availability:** Mac Catalyst 15.0+, macOS 12.0+

```occ
- (instancetype) initExcludingProcesses:(NSArray<NSNumber *> *) processesObjectIDsToExcludeFromTap andDeviceUID:(NSString *) deviceUID withStream:(NSInteger) stream;
```

## Parameters

- `processesObjectIDsToExcludeFromTap`: An NSArray of NSNumbers where each NSNumber holds an AudioObjectID of the process object to exclude from the tap. All other processes that output audio will be included in the tap.
- `deviceUID`: The device UID of the output device whose audio will be captured
- `stream`: NSInteger that represents the index of the stream on the device whose audio will be captured. The format of the tap will match the format of this stream.

## Discussion

Mix all process audio streams destined for the selected device stream except the given processes
