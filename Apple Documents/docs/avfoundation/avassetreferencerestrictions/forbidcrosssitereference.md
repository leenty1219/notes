---
title: "forbidCrossSiteReference"
path: /documentation/avfoundation/avassetreferencerestrictions/forbidcrosssitereference
url: https://developer.apple.com/documentation/avfoundation/avassetreferencerestrictions/forbidcrosssitereference
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# forbidCrossSiteReference

*Type Property*

A remote asset shouldn’t follow references to remote media data stored at a different host.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var forbidCrossSiteReference: AVAssetReferenceRestrictions { get }
```

## See Also

### Reference restrictions

- [`forbidAll`](forbidall.md) — The asset can only reference media stored within its container file.
- [`forbidRemoteReferenceToLocal`](forbidremotereferencetolocal.md) — A remote asset shouldn’t follow references to local media.
- [`forbidLocalReferenceToRemote`](forbidlocalreferencetoremote.md) — A local asset shouldn’t follow references to remote media.
- [`forbidLocalReferenceToLocal`](forbidlocalreferencetolocal.md) — A local asset shouldn’t follow references to local media data stored outside its container file.
- [`defaultPolicy`](defaultpolicy.md) — The asset should use the default reference restrictions policy.
