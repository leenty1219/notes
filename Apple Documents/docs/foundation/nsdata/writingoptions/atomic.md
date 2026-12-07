---
title: "atomic"
path: /documentation/foundation/nsdata/writingoptions/atomic
url: https://developer.apple.com/documentation/foundation/nsdata/writingoptions/atomic
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# atomic

*Type Property*

An option to write data to an auxiliary file first and then replace the original file with the auxiliary file when the write completes.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var atomic: NSData.WritingOptions { get }
```

## Discussion

This option is equivalent to using a write method that takes the parameter `atomically` as [`true`](../../../swift/true.md).

## See Also

### Constants

- [`withoutOverwriting`](withoutoverwriting.md) — An option that attempts to write data to a file and fails with an error if the destination file already exists.
- [`noFileProtection`](nofileprotection.md) — An option to not encrypt the file when writing it out.
- [`completeFileProtection`](completefileprotection.md) — An option to make the file accessible only while the device is unlocked.
- [`completeFileProtectionUnlessOpen`](completefileprotectionunlessopen.md) — An option to allow the file to be accessible while the device is unlocked or the file is already open.
- [`completeFileProtectionUntilFirstUserAuthentication`](completefileprotectionuntilfirstuserauthentication.md) — An option to allow the file to be accessible after a user first unlocks the device.
- [`fileProtectionMask`](fileprotectionmask.md) — An option the system uses when determining the file protection options that the system assigns to the data.
- [`completeFileProtectionWhenUserInactive`](completefileprotectionwhenuserinactive.md) — An option to allow the file to be accessible after a user first unlocks the device.
