---
title: "AVAssetReferenceRestrictionForbidNone"
path: /documentation/avfoundation/avassetreferencerestrictions/avassetreferencerestrictionforbidnone
url: https://developer.apple.com/documentation/avfoundation/avassetreferencerestrictions/avassetreferencerestrictionforbidnone
kind: case
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAssetReferenceRestrictionForbidNone

*Enumeration Case*

The asset should follow all media references.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
AVAssetReferenceRestrictionForbidNone
```

## See Also

### Reference restrictions

- [`forbidAll`](forbidall.md) — The asset can only reference media stored within its container file.
- [`forbidRemoteReferenceToLocal`](forbidremotereferencetolocal.md) — A remote asset shouldn’t follow references to local media.
- [`forbidLocalReferenceToRemote`](forbidlocalreferencetoremote.md) — A local asset shouldn’t follow references to remote media.
- [`forbidCrossSiteReference`](forbidcrosssitereference.md) — A remote asset shouldn’t follow references to remote media data stored at a different host.
- [`forbidLocalReferenceToLocal`](forbidlocalreferencetolocal.md) — A local asset shouldn’t follow references to local media data stored outside its container file.
- [`defaultPolicy`](defaultpolicy.md) — The asset should use the default reference restrictions policy.
