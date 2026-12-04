---
title: "CATapDescription"
path: /documentation/coreaudio/catapdescription
url: https://developer.apple.com/documentation/coreaudio/catapdescription
kind: class
module: Core Audio
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# CATapDescription

*Class*

This class describes a tap object that contains an input stream.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
class CATapDescription
```

## Overview

The input stream is a mix of all of the specified processes’ output audio.

## Topics

### Initializers

- [`init()`](catapdescription/init().md)
- [`init(excludingProcesses:deviceUID:stream:)`](catapdescription/init(excludingprocesses_deviceuid_stream_)~740872.md)
- [`init(monoGlobalTapButExcludeProcesses:)`](catapdescription/init(monoglobaltapbutexcludeprocesses_)~64b722.md)
- [`init(monoMixdownOfProcesses:)`](catapdescription/init(monomixdownofprocesses_)~fd306c.md)
- [`init(processes:deviceUID:stream:)`](catapdescription/init(processes_deviceuid_stream_)~6b7dc6.md)
- [`init(stereoGlobalTapButExcludeProcesses:)`](catapdescription/init(stereoglobaltapbutexcludeprocesses_)~db83dc.md)
- [`init(stereoMixdownOfProcesses:)`](catapdescription/init(stereomixdownofprocesses_)~4f3a54.md)

### Instance Properties

- [`bundleIDs`](catapdescription/bundleids.md)
- [`deviceUID`](catapdescription/deviceuid.md)
- [`isExclusive`](catapdescription/isexclusive.md)
- [`isMixdown`](catapdescription/ismixdown.md)
- [`isMono`](catapdescription/ismono.md)
- [`isPrivate`](catapdescription/isprivate.md)
- [`isProcessRestoreEnabled`](catapdescription/isprocessrestoreenabled.md)
- [`muteBehavior`](catapdescription/mutebehavior.md)
- [`name`](catapdescription/name.md)
- [`processes`](catapdescription/processes-1m4cr.md)
- [`stream`](catapdescription/stream-ajk3.md)
- [`uuid`](catapdescription/uuid.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
