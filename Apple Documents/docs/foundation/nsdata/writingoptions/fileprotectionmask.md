---
title: "fileProtectionMask"
path: /documentation/foundation/nsdata/writingoptions/fileprotectionmask
url: https://developer.apple.com/documentation/foundation/nsdata/writingoptions/fileprotectionmask
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 11.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileProtectionMask

*Type Property*

An option the system uses when determining the file protection options that the system assigns to the data.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 11.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var fileProtectionMask: NSData.WritingOptions { get }
```

## See Also

### Constants

- [`atomic`](atomic.md) — An option to write data to an auxiliary file first and then replace the original file with the auxiliary file when the write completes.
- [`withoutOverwriting`](withoutoverwriting.md) — An option that attempts to write data to a file and fails with an error if the destination file already exists.
- [`noFileProtection`](nofileprotection.md) — An option to not encrypt the file when writing it out.
- [`completeFileProtection`](completefileprotection.md) — An option to make the file accessible only while the device is unlocked.
- [`completeFileProtectionUnlessOpen`](completefileprotectionunlessopen.md) — An option to allow the file to be accessible while the device is unlocked or the file is already open.
- [`completeFileProtectionUntilFirstUserAuthentication`](completefileprotectionuntilfirstuserauthentication.md) — An option to allow the file to be accessible after a user first unlocks the device.
- [`completeFileProtectionWhenUserInactive`](completefileprotectionwhenuserinactive.md) — An option to allow the file to be accessible after a user first unlocks the device.
