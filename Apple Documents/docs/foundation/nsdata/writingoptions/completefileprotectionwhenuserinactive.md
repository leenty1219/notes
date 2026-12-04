---
title: "completeFileProtectionWhenUserInactive"
path: /documentation/foundation/nsdata/writingoptions/completefileprotectionwhenuserinactive
url: https://developer.apple.com/documentation/foundation/nsdata/writingoptions/completefileprotectionwhenuserinactive
kind: property
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# completeFileProtectionWhenUserInactive

*Type Property*

An option to allow the file to be accessible after a user first unlocks the device.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static var completeFileProtectionWhenUserInactive: NSData.WritingOptions { get }
```

## Discussion

The app can read or write to the file while the device is unlocked, but while it’s booting up, the file has the protection equivalent to `NSDataWritingFileProtectionComplete`.

## See Also

### Constants

- [`atomic`](atomic.md) — An option to write data to an auxiliary file first and then replace the original file with the auxiliary file when the write completes.
- [`withoutOverwriting`](withoutoverwriting.md) — An option that attempts to write data to a file and fails with an error if the destination file already exists.
- [`noFileProtection`](nofileprotection.md) — An option to not encrypt the file when writing it out.
- [`completeFileProtection`](completefileprotection.md) — An option to make the file accessible only while the device is unlocked.
- [`completeFileProtectionUnlessOpen`](completefileprotectionunlessopen.md) — An option to allow the file to be accessible while the device is unlocked or the file is already open.
- [`completeFileProtectionUntilFirstUserAuthentication`](completefileprotectionuntilfirstuserauthentication.md) — An option to allow the file to be accessible after a user first unlocks the device.
- [`fileProtectionMask`](fileprotectionmask.md) — An option the system uses when determining the file protection options that the system assigns to the data.
