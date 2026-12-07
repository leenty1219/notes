---
title: "complete"
path: /documentation/foundation/fileprotectiontype/complete
url: https://developer.apple.com/documentation/foundation/fileprotectiontype/complete
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# complete

*Type Property*

The file is stored in an encrypted format on disk and cannot be read from or written to while the device is locked or booting.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let complete: FileProtectionType
```

## See Also

### Working with Protection Levels

- [`completeUnlessOpen`](completeunlessopen.md) — The file is stored in an encrypted format on disk after it is closed.
- [`completeUntilFirstUserAuthentication`](completeuntilfirstuserauthentication.md) — The file is stored in an encrypted format on disk and cannot be accessed until after the device has booted.
- [`none`](none.md) — The file has no special protections associated with it.
