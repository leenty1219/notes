---
title: "invalidateAllPersistableContentKeys(forApp:options:completionHandler:)"
path: /documentation/avfoundation/avcontentkeysession/invalidateallpersistablecontentkeys(forapp:options:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avcontentkeysession/invalidateallpersistablecontentkeys(forapp:options:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 12.2+, iPadOS 12.2+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 17.0+, visionOS 1.0+, watchOS 7.0+"
---

# invalidateAllPersistableContentKeys(forApp:options:completionHandler:)

*Instance Method*

Invalidates all of an app’s persistable content keys and creates a secure server playback context (SPC) to verify the outcome of an invalidation request.

**Availability:** iOS 12.2+, iPadOS 12.2+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 17.0+, visionOS 1.0+, watchOS 7.0+

```swift
func invalidateAllPersistableContentKeys(forApp appIdentifier: Data, options: [AVContentKeySessionServerPlaybackContextOption : Any]? = nil, completionHandler handler: @escaping @Sendable (Data?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func invalidateAllPersistableContentKeys(forApp appIdentifier: Data, options: [AVContentKeySessionServerPlaybackContextOption : Any]? = nil) async throws -> Data
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `appIdentifier`: An opaque identifier for the app.
- `options`: Additional data necessary to generate the server playback context. Pass `nil` to indicate no additional options.

  See [`AVContentKeySessionServerPlaybackContextOption`](../avcontentkeysessionserverplaybackcontextoption.md) for supported options.
- `handler`: The completion handler callback.

## See Also

### Invalidating content keys

- [`invalidatePersistableContentKey(_:options:completionHandler:)`](invalidatepersistablecontentkey(__options_completionhandler_)~508ddf.md) — Invalidates the persistable content key and creates a secure server playback context (SPC) to verify the outcome of an invalidation request.
- [`AVContentKeySessionServerPlaybackContextOption`](../avcontentkeysessionserverplaybackcontextoption.md) — Options for specifying additional information for generating server playback context (SPC).
