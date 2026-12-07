---
title: "forbidRemoteReferenceToLocal"
path: /documentation/avfoundation/avassetreferencerestrictions/forbidremotereferencetolocal
url: https://developer.apple.com/documentation/avfoundation/avassetreferencerestrictions/forbidremotereferencetolocal
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# forbidRemoteReferenceToLocal

*Type Property*

A remote asset shouldn’t follow references to local media.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var forbidRemoteReferenceToLocal: AVAssetReferenceRestrictions { get }
```

## See Also

### Reference restrictions

- [`forbidAll`](forbidall.md) — The asset can only reference media stored within its container file.
- [`forbidLocalReferenceToRemote`](forbidlocalreferencetoremote.md) — A local asset shouldn’t follow references to remote media.
- [`forbidCrossSiteReference`](forbidcrosssitereference.md) — A remote asset shouldn’t follow references to remote media data stored at a different host.
- [`forbidLocalReferenceToLocal`](forbidlocalreferencetolocal.md) — A local asset shouldn’t follow references to local media data stored outside its container file.
- [`defaultPolicy`](defaultpolicy.md) — The asset should use the default reference restrictions policy.
