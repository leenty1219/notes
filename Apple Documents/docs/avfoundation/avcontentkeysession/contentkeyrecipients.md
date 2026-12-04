---
title: "contentKeyRecipients"
path: /documentation/avfoundation/avcontentkeysession/contentkeyrecipients
url: https://developer.apple.com/documentation/avfoundation/avcontentkeysession/contentkeyrecipients
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# contentKeyRecipients

*Instance Property*

An array of content key recipients.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var contentKeyRecipients: [any AVContentKeyRecipient] { get }
```

## See Also

### Managing content key recipients

- [`AVContentKeyRecipient`](../avcontentkeyrecipient.md) — A protocol for requiring decryption keys for media data.
- [`addContentKeyRecipient(_:)`](addcontentkeyrecipient(__)~c721b2.md) — Tells the delegate that the specified recipient should have access to the decryption keys loaded with the session.
- [`removeContentKeyRecipient(_:)`](removecontentkeyrecipient(__)~45d986.md) — Tells the delegate to remove the specified recipient.
