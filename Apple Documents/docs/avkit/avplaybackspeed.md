---
title: "AVPlaybackSpeed"
path: /documentation/avkit/avplaybackspeed
url: https://developer.apple.com/documentation/avkit/avplaybackspeed
kind: class
module: AVKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# AVPlaybackSpeed

*Class*

An object that represents a user-selectable playback speed in a playback user interface.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
class AVPlaybackSpeed
```

## Topics

### Retrieving default speeds

- [`systemDefaultSpeeds`](avplaybackspeed/systemdefaultspeeds.md) — A list of playback speeds the system uses by default.

### Creating a playback speed

- [`init(rate:localizedName:)`](avplaybackspeed/init(rate_localizedname_)~4a0160.md) — Creates a playback speed with a rate and localized name.

### Inspecting speed details

- [`rate`](avplaybackspeed/rate.md) — The playback rate to use when you select this speed.
- [`localizedName`](avplaybackspeed/localizedname.md) — A localized name for a speed that’s suitable for display in a user interface.
- [`localizedNumericName`](avplaybackspeed/localizednumericname.md) — A localized numeric name for a speed that’s suitable for display in a user interface.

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

## See Also

### Configuring the playback speed

- [`speeds`](avplayerview/speeds.md) — A list of user-selectable playback speeds to show in the playback speed control.
- [`selectedSpeed`](avplayerview/selectedspeed.md) — The currently selected playback speed.
- [`selectSpeed(_:)`](avplayerview/selectspeed(__)~2b3b1f.md) — Selects a specified playback speed.
