---
title: "forbidLocalReferenceToLocal"
path: /documentation/avfoundation/avassetreferencerestrictions/forbidlocalreferencetolocal
url: https://developer.apple.com/documentation/avfoundation/avassetreferencerestrictions/forbidlocalreferencetolocal
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# forbidLocalReferenceToLocal

*Type Property*

A local asset shouldn’t follow references to local media data stored outside its container file.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var forbidLocalReferenceToLocal: AVAssetReferenceRestrictions { get }
```

## See Also

### Reference restrictions

- [`forbidAll`](forbidall.md) — The asset can only reference media stored within its container file.
- [`forbidRemoteReferenceToLocal`](forbidremotereferencetolocal.md) — A remote asset shouldn’t follow references to local media.
- [`forbidLocalReferenceToRemote`](forbidlocalreferencetoremote.md) — A local asset shouldn’t follow references to remote media.
- [`forbidCrossSiteReference`](forbidcrosssitereference.md) — A remote asset shouldn’t follow references to remote media data stored at a different host.
- [`defaultPolicy`](defaultpolicy.md) — The asset should use the default reference restrictions policy.
