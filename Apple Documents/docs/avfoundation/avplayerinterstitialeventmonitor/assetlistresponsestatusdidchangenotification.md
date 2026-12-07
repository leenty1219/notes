---
title: "assetListResponseStatusDidChangeNotification"
path: /documentation/avfoundation/avplayerinterstitialeventmonitor/assetlistresponsestatusdidchangenotification
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialeventmonitor/assetlistresponsestatusdidchangenotification
kind: property
module: AVFoundation
platforms: "iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+"
---

# assetListResponseStatusDidChangeNotification

*Type Property*

A notification the system posts when the status of an interstitial event’s asset list response changes.

**Availability:** iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+

```swift
class let assetListResponseStatusDidChangeNotification: NSNotification.Name
```

## Discussion

Notifications of this type provide a [`userInfo`](../../foundation/notification/userinfo.md) dictionary that can contain values for the keys listed below.

## Topics

### User information keys

- [`assetListResponseStatusDidChangeEventKey`](assetlistresponsestatusdidchangeeventkey.md) — A key to retrieve the interstitial event that has an asset list response status change.
- [`assetListResponseStatusDidChangeStatusKey`](assetlistresponsestatusdidchangestatuskey.md) — A key to retrieve the asset list response status.
- [`assetListResponseStatusDidChangeErrorKey`](assetlistresponsestatusdidchangeerrorkey.md) — A key to retrieve the error related to a change in an interstitial event’s asset list response.

## See Also

### Monitoring the asset list response

- [`AVPlayerInterstitialEventAssetListResponseStatus`](../avplayerinterstitialeventassetlistresponsestatus.md) — Constants that describe the status of the asset list response for an interstitial event.
