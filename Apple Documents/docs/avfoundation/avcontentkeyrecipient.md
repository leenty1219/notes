---
title: "AVContentKeyRecipient"
path: /documentation/avfoundation/avcontentkeyrecipient
url: https://developer.apple.com/documentation/avfoundation/avcontentkeyrecipient
kind: protocol
module: AVFoundation
platforms: "iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+"
---

# AVContentKeyRecipient

*Protocol*

A protocol for requiring decryption keys for media data.

**Availability:** iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+

```swift
protocol AVContentKeyRecipient
```

## Topics

### Verifying decryption key requirements

- [`mayRequireContentKeysForMediaDataProcessing`](avcontentkeyrecipient/mayrequirecontentkeysformediadataprocessing.md) — A Boolean value that indicates whether the recipient requires decryption keys for media data to enable processing.
- [`contentKeySession(_:didProvide:)`](avcontentkeyrecipient/contentkeysession(__didprovide_)~1dc274.md) — Tells the recipient that a content key is available.

## Relationships

### Conforming Types

- [`AVFragmentedAsset`](avfragmentedasset.md) — An asset with a duration that the system can extend without modifying its existing media data.
- [`AVURLAsset`](avurlasset.md) — An asset that represents media at a local or remote URL.

## See Also

### Managing content key recipients

- [`contentKeyRecipients`](avcontentkeysession/contentkeyrecipients.md) — An array of content key recipients.
- [`addContentKeyRecipient(_:)`](avcontentkeysession/addcontentkeyrecipient(__)~c721b2.md) — Tells the delegate that the specified recipient should have access to the decryption keys loaded with the session.
- [`removeContentKeyRecipient(_:)`](avcontentkeysession/removecontentkeyrecipient(__)~45d986.md) — Tells the delegate to remove the specified recipient.
