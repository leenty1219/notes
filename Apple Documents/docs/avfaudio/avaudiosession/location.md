---
title: "AVAudioSession.Location"
path: /documentation/avfaudio/avaudiosession/location
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/location
kind: struct
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.Location

*Structure*

Constants that describe the location of the data source on device.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
struct Location
```

## Topics

### Creating a location

- [`init(rawValue:)`](location/init(rawvalue_)~856649.md) — Creates a new instance with the raw value you specify.

### Getting standard locations

- [`lower`](location/lower.md) — A value that indicates that the data source is located near the bottom end of the device.
- [`upper`](location/upper.md) — A value that indicates that the data source is located near the top end of the device.

### Deprecated

- [Deprecated symbols](../location-deprecated-symbols.md) — Review unsupported symbols and their replacements.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Retrieving the data source location

- [`location`](../avaudiosessiondatasourcedescription/location.md) — The location of the data source on the device.
