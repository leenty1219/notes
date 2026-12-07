---
title: "unusedTrackID()"
path: /documentation/avfoundation/avasset/unusedtrackid()
url: https://developer.apple.com/documentation/avfoundation/avasset/unusedtrackid()
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)"
---

# unusedTrackID()

*Instance Method*

Returns an identifier that no other tracks in the asset use.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)

```swift
func unusedTrackID() -> CMPersistentTrackID
```

## Return Value

An unused [`CMPersistentTrackID`](../../coremedia/cmpersistenttrackid.md) value.
