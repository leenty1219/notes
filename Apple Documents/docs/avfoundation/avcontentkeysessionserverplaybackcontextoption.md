---
title: "AVContentKeySessionServerPlaybackContextOption"
path: /documentation/avfoundation/avcontentkeysessionserverplaybackcontextoption
url: https://developer.apple.com/documentation/avfoundation/avcontentkeysessionserverplaybackcontextoption
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVContentKeySessionServerPlaybackContextOption

*Structure*

Options for specifying additional information for generating server playback context (SPC).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVContentKeySessionServerPlaybackContextOption
```

## Topics

### Server playback context options

- [`protocolVersions`](avcontentkeysessionserverplaybackcontextoption/protocolversions.md) — Specifies the versions of the content protection protocols supported by the application.
- [`serverChallenge`](avcontentkeysessionserverplaybackcontextoption/serverchallenge.md) — Specifies a nonce to include in the secure server playback context (SPC) to prevent replay attacks.

### Initializing an options structure

- [`init(rawValue:)`](avcontentkeysessionserverplaybackcontextoption/init(rawvalue_)~856649.md) — Creates a playback context options structure with the specified raw value.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Invalidating content keys

- [`invalidatePersistableContentKey(_:options:completionHandler:)`](avcontentkeysession/invalidatepersistablecontentkey(__options_completionhandler_)~508ddf.md) — Invalidates the persistable content key and creates a secure server playback context (SPC) to verify the outcome of an invalidation request.
- [`invalidateAllPersistableContentKeys(forApp:options:completionHandler:)`](avcontentkeysession/invalidateallpersistablecontentkeys(forapp_options_completionhandler_)~1d9718.md) — Invalidates all of an app’s persistable content keys and creates a secure server playback context (SPC) to verify the outcome of an invalidation request.
