---
title: "AssetPack.Status"
path: /documentation/backgroundassets/assetpack/status
url: https://developer.apple.com/documentation/backgroundassets/assetpack/status
kind: struct
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# AssetPack.Status

*Structure*

The status of an asset pack.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
struct Status
```

## Topics

### Tracking downloads

- [`downloadAvailable`](status/downloadavailable.md) — A status value that indicates that the asset pack is available to download.
- [`downloading`](status/downloading.md) — A status value that indicates that the system is currently downloading the asset pack.
- [`downloaded`](status/downloaded.md) — A status value that indicates that the system finished downloading the asset pack.

### Updating assets

- [`upToDate`](status/uptodate.md) — A status value that indicates that the downloaded asset pack is up to date.
- [`outOfDate`](status/outofdate.md) — A status value that indicates that the downloaded asset pack is out of date.
- [`obsolete`](status/obsolete.md) — A status value that indicates that the asset pack is no longer available to download.
- [`updateAvailable`](status/updateavailable.md) — A status value that indicates that an update to the asset pack is available to download.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Accessing asset details

- [`userInfo`](userinfo.md) — JSON-encoded custom information that’s associated with the asset pack.
