---
title: "AVPlayerInterstitialEventAssetListResponseStatus"
path: /documentation/avfoundation/avplayerinterstitialeventassetlistresponsestatus
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialeventassetlistresponsestatus
kind: enum
module: AVFoundation
platforms: "iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+"
---

# AVPlayerInterstitialEventAssetListResponseStatus

*Enumeration*

Constants that describe the status of the asset list response for an interstitial event.

**Availability:** iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+

```swift
enum AVPlayerInterstitialEventAssetListResponseStatus
```

## Topics

### Status values

- [`AVPlayerInterstitialEventAssetListResponseStatus.available`](avplayerinterstitialeventassetlistresponsestatus/available.md) — Indicates that a valid asset list response is available.
- [`AVPlayerInterstitialEventAssetListResponseStatus.cleared`](avplayerinterstitialeventassetlistresponsestatus/cleared.md) — Indicates that the system cleared the asset list response.
- [`AVPlayerInterstitialEventAssetListResponseStatus.unavailable`](avplayerinterstitialeventassetlistresponsestatus/unavailable.md) — Indicates that the asset list response is unavailable.

### Initializers

- [`init(rawValue:)`](avplayerinterstitialeventassetlistresponsestatus/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Monitoring the asset list response

- [`assetListResponseStatusDidChangeNotification`](avplayerinterstitialeventmonitor/assetlistresponsestatusdidchangenotification.md) — A notification the system posts when the status of an interstitial event’s asset list response changes.
