---
title: "makeSecureTokenForExpirationDate(ofPersistableContentKey:completionHandler:)"
path: /documentation/avfoundation/avcontentkeysession/makesecuretokenforexpirationdate(ofpersistablecontentkey:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avcontentkeysession/makesecuretokenforexpirationdate(ofpersistablecontentkey:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 17.0+, visionOS 1.0+, watchOS 7.0+"
---

# makeSecureTokenForExpirationDate(ofPersistableContentKey:completionHandler:)

*Instance Method*

Creates a secure server playback context that the client sends to the key server to get an expiration date for the given persistable content key data.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 17.0+, visionOS 1.0+, watchOS 7.0+

```swift
func makeSecureTokenForExpirationDate(ofPersistableContentKey persistableContentKeyData: Data, completionHandler handler: @escaping @Sendable (Data?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func makeSecureTokenForExpirationDate(ofPersistableContentKey persistableContentKeyData: Data) async throws -> Data
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `persistableContentKeyData`: The previously created persistable content key data.
- `handler`: A block called after the secure token is ready.

  - **secureTokenData**: The new secure token.
- **error**: A parameter that holds the error object that explains the error. If no error occurred, the value of this parameter is `nil`.

## See Also

### Managing expiration

- [`expire()`](expire().md) — Tells the delegate that the session expired as the result of normal, intentional processes.
- [`renewExpiringResponseData(for:)`](renewexpiringresponsedata(for_)~326e38.md) — Tells the delegate that previously provided response data for a content key request is about to expire.
- [`contentProtectionSessionIdentifier`](contentprotectionsessionidentifier.md) — The identifier for the current content protection session.
