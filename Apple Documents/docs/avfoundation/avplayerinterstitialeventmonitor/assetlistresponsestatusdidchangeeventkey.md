---
title: "assetListResponseStatusDidChangeEventKey"
path: /documentation/avfoundation/avplayerinterstitialeventmonitor/assetlistresponsestatusdidchangeeventkey
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialeventmonitor/assetlistresponsestatusdidchangeeventkey
kind: property
module: AVFoundation
platforms: "iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+"
---

# assetListResponseStatusDidChangeEventKey

*Type Property*

A key to retrieve the interstitial event that has an asset list response status change.

**Availability:** iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+

```swift
class let assetListResponseStatusDidChangeEventKey: String
```

## Discussion

Use this key to retrieve the [`AVPlayerInterstitialEvent`](../avplayerinterstitialevent.md) object that has an updates asset list response.

## See Also

### User information keys

- [`assetListResponseStatusDidChangeStatusKey`](assetlistresponsestatusdidchangestatuskey.md) — A key to retrieve the asset list response status.
- [`assetListResponseStatusDidChangeErrorKey`](assetlistresponsestatusdidchangeerrorkey.md) — A key to retrieve the error related to a change in an interstitial event’s asset list response.
