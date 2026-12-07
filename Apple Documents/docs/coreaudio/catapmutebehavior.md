---
title: "CATapMuteBehavior"
path: /documentation/coreaudio/catapmutebehavior
url: https://developer.apple.com/documentation/coreaudio/catapmutebehavior
kind: enum
module: Core Audio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+"
---

# CATapMuteBehavior

*Enumeration*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+

```swift
enum CATapMuteBehavior
```

## Overview

CATapMuteBehavior describes the playback behavior of the process being tapped. The default value is CATapUnmuted.

```
Audio is captured by the tap and also sent to the audio hardware
```

```
Audio is captured by the tap but no audio is sent from the process to the audio hardware
```

```
Audio is captured by the tap and also sent to the audio hardware until the tap is read by another audio client. 
For the duration of the read activity on the tap no audio is sent to the audio hardware.
```

## Topics

### Enumeration Cases

- [`CATapMuteBehavior.muted`](catapmutebehavior/muted.md)
- [`CATapMuteBehavior.mutedWhenTapped`](catapmutebehavior/mutedwhentapped.md)
- [`CATapMuteBehavior.unmuted`](catapmutebehavior/unmuted.md)

### Initializers

- [`init(rawValue:)`](catapmutebehavior/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Enumerations

- [Anonymous](1580748-anonymous.md)
- [Anonymous](1580731-anonymous.md)
- [Anonymous](1580722-anonymous.md)
- [Anonymous](1580720-anonymous.md)
- [Anonymous](1580736-anonymous.md)
- [Anonymous](1580737-anonymous.md)
- [Anonymous](1580746-anonymous.md)
- [Anonymous](1580723-anonymous.md)
- [Anonymous](1580747-anonymous.md)
- [Anonymous](1580749-anonymous.md)
- [Anonymous](1580719-anonymous.md)
- [Anonymous](1580715-anonymous.md)
- [Anonymous](1580740-anonymous.md)
- [Anonymous](1580741-anonymous.md)
- [Anonymous](1580726-anonymous.md)
