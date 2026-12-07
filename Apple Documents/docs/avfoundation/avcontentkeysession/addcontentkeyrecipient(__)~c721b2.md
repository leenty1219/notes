---
title: "addContentKeyRecipient(_:)"
path: /documentation/avfoundation/avcontentkeysession/addcontentkeyrecipient(_:)
url: https://developer.apple.com/documentation/avfoundation/avcontentkeysession/addcontentkeyrecipient(_:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# addContentKeyRecipient(_:)

*Instance Method*

Tells the delegate that the specified recipient should have access to the decryption keys loaded with the session.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func addContentKeyRecipient(_ recipient: any AVContentKeyRecipient)
```

## Parameters

- `recipient`: The content key recipient to use for the session.

## Discussion

Don’t add a recipient to a session that has expired or had already begun to process media data.

## See Also

### Managing content key recipients

- [`contentKeyRecipients`](contentkeyrecipients.md) — An array of content key recipients.
- [`AVContentKeyRecipient`](../avcontentkeyrecipient.md) — A protocol for requiring decryption keys for media data.
- [`removeContentKeyRecipient(_:)`](removecontentkeyrecipient(__)~45d986.md) — Tells the delegate to remove the specified recipient.
