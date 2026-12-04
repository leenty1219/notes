---
title: "invalidatePersistableContentKey(_:options:completionHandler:)"
path: /documentation/avfoundation/avcontentkeysession/invalidatepersistablecontentkey(_:options:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avcontentkeysession/invalidatepersistablecontentkey(_:options:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 12.2+, iPadOS 12.2+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 17.0+, visionOS 1.0+, watchOS 7.0+"
---

# invalidatePersistableContentKey(_:options:completionHandler:)

*Instance Method*

Invalidates the persistable content key and creates a secure server playback context (SPC) to verify the outcome of an invalidation request.

**Availability:** iOS 12.2+, iPadOS 12.2+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 17.0+, visionOS 1.0+, watchOS 7.0+

```swift
func invalidatePersistableContentKey(_ persistableContentKeyData: Data, options: [AVContentKeySessionServerPlaybackContextOption : Any]? = nil, completionHandler handler: @escaping @Sendable (Data?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func invalidatePersistableContentKey(_ persistableContentKeyData: Data, options: [AVContentKeySessionServerPlaybackContextOption : Any]? = nil) async throws -> Data
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `persistableContentKeyData`: The persistable content key data to invalidate.
- `options`: Additional options to use when generating the server playback context. Pass `nil` to indicate no additional options.
- `handler`: The completion handler callback.

## See Also

### Invalidating content keys

- [`invalidateAllPersistableContentKeys(forApp:options:completionHandler:)`](invalidateallpersistablecontentkeys(forapp_options_completionhandler_)~1d9718.md) — Invalidates all of an app’s persistable content keys and creates a secure server playback context (SPC) to verify the outcome of an invalidation request.
- [`AVContentKeySessionServerPlaybackContextOption`](../avcontentkeysessionserverplaybackcontextoption.md) — Options for specifying additional information for generating server playback context (SPC).
