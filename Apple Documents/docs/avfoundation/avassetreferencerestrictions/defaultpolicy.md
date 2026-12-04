---
title: "defaultPolicy"
path: /documentation/avfoundation/avassetreferencerestrictions/defaultpolicy
url: https://developer.apple.com/documentation/avfoundation/avassetreferencerestrictions/defaultpolicy
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# defaultPolicy

*Type Property*

The asset should use the default reference restrictions policy.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var defaultPolicy: AVAssetReferenceRestrictions { get }
```

## Discussion

The default policy is [`forbidLocalReferenceToRemote`](forbidlocalreferencetoremote.md).

## See Also

### Reference restrictions

- [`forbidAll`](forbidall.md) — The asset can only reference media stored within its container file.
- [`forbidRemoteReferenceToLocal`](forbidremotereferencetolocal.md) — A remote asset shouldn’t follow references to local media.
- [`forbidLocalReferenceToRemote`](forbidlocalreferencetoremote.md) — A local asset shouldn’t follow references to remote media.
- [`forbidCrossSiteReference`](forbidcrosssitereference.md) — A remote asset shouldn’t follow references to remote media data stored at a different host.
- [`forbidLocalReferenceToLocal`](forbidlocalreferencetolocal.md) — A local asset shouldn’t follow references to local media data stored outside its container file.
