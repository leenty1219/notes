---
title: "removeContentKeyRecipient(_:)"
path: /documentation/avfoundation/avcontentkeysession/removecontentkeyrecipient(_:)
url: https://developer.apple.com/documentation/avfoundation/avcontentkeysession/removecontentkeyrecipient(_:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# removeContentKeyRecipient(_:)

*Instance Method*

Tells the delegate to remove the specified recipient.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func removeContentKeyRecipient(_ recipient: any AVContentKeyRecipient)
```

## Parameters

- `recipient`: The content key recipient to remove.

## See Also

### Managing content key recipients

- [`contentKeyRecipients`](contentkeyrecipients.md) — An array of content key recipients.
- [`AVContentKeyRecipient`](../avcontentkeyrecipient.md) — A protocol for requiring decryption keys for media data.
- [`addContentKeyRecipient(_:)`](addcontentkeyrecipient(__)~c721b2.md) — Tells the delegate that the specified recipient should have access to the decryption keys loaded with the session.
