---
title: "forbidAll"
path: /documentation/avfoundation/avassetreferencerestrictions/forbidall
url: https://developer.apple.com/documentation/avfoundation/avassetreferencerestrictions/forbidall
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# forbidAll

*Type Property*

The asset can only reference media stored within its container file.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var forbidAll: AVAssetReferenceRestrictions { get }
```

## See Also

### Reference restrictions

- [`forbidRemoteReferenceToLocal`](forbidremotereferencetolocal.md) — A remote asset shouldn’t follow references to local media.
- [`forbidLocalReferenceToRemote`](forbidlocalreferencetoremote.md) — A local asset shouldn’t follow references to remote media.
- [`forbidCrossSiteReference`](forbidcrosssitereference.md) — A remote asset shouldn’t follow references to remote media data stored at a different host.
- [`forbidLocalReferenceToLocal`](forbidlocalreferencetolocal.md) — A local asset shouldn’t follow references to local media data stored outside its container file.
- [`defaultPolicy`](defaultpolicy.md) — The asset should use the default reference restrictions policy.
