---
title: "expire()"
path: /documentation/avfoundation/avcontentkeysession/expire()
url: https://developer.apple.com/documentation/avfoundation/avcontentkeysession/expire()
kind: method
module: AVFoundation
platforms: "iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+"
---

# expire()

*Instance Method*

Tells the delegate that the session expired as the result of normal, intentional processes.

**Availability:** iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+

```swift
func expire()
```

## See Also

### Managing expiration

- [`makeSecureTokenForExpirationDate(ofPersistableContentKey:completionHandler:)`](makesecuretokenforexpirationdate(ofpersistablecontentkey_completionhandler_)~2fd184.md) — Creates a secure server playback context that the client sends to the key server to get an expiration date for the given persistable content key data.
- [`renewExpiringResponseData(for:)`](renewexpiringresponsedata(for_)~326e38.md) — Tells the delegate that previously provided response data for a content key request is about to expire.
- [`contentProtectionSessionIdentifier`](contentprotectionsessionidentifier.md) — The identifier for the current content protection session.
