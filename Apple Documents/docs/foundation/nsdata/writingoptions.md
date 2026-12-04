---
title: "NSData.WritingOptions"
path: /documentation/foundation/nsdata/writingoptions
url: https://developer.apple.com/documentation/foundation/nsdata/writingoptions
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSData.WritingOptions

*Structure*

Options for methods used to write data objects.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct WritingOptions
```

## Topics

### Initializers

- [`init(rawValue:)`](writingoptions/init(rawvalue_)~856649.md)

### Constants

- [`atomic`](writingoptions/atomic.md) — An option to write data to an auxiliary file first and then replace the original file with the auxiliary file when the write completes.
- [`withoutOverwriting`](writingoptions/withoutoverwriting.md) — An option that attempts to write data to a file and fails with an error if the destination file already exists.
- [`noFileProtection`](writingoptions/nofileprotection.md) — An option to not encrypt the file when writing it out.
- [`completeFileProtection`](writingoptions/completefileprotection.md) — An option to make the file accessible only while the device is unlocked.
- [`completeFileProtectionUnlessOpen`](writingoptions/completefileprotectionunlessopen.md) — An option to allow the file to be accessible while the device is unlocked or the file is already open.
- [`completeFileProtectionUntilFirstUserAuthentication`](writingoptions/completefileprotectionuntilfirstuserauthentication.md) — An option to allow the file to be accessible after a user first unlocks the device.
- [`fileProtectionMask`](writingoptions/fileprotectionmask.md) — An option the system uses when determining the file protection options that the system assigns to the data.
- [`completeFileProtectionWhenUserInactive`](writingoptions/completefileprotectionwhenuserinactive.md) — An option to allow the file to be accessible after a user first unlocks the device.

### Legacy Constants

- [`atomicWrite`](writingoptions/atomicwrite.md) — An option that attempts to write data to an auxiliary file first and then exchange the files. *(deprecated)*
- [`atomicWrite`](writingoptions/atomicwrite.md) — An option that attempts to write data to an auxiliary file first and then exchange the files. *(deprecated)*

### Entitlements

- [`Data Protection Entitlement`](../../bundleresources/entitlements/com.apple.developer.default-data-protection.md) — The level of data protection for sensitive user data when an app accesses it on a device.

### Instance Methods

- [`contains(_:)`](writingoptions/contains(__)~6f3567.md)
- [`formIntersection(_:)`](writingoptions/formintersection(__)~55c8a2.md)
- [`formSymmetricDifference(_:)`](writingoptions/formsymmetricdifference(__)~30d3a2.md)
- [`formUnion(_:)`](writingoptions/formunion(__)~9e2b1c.md)
- [`insert(_:)`](writingoptions/insert(__)~85d6ba.md)
- [`isSubset(of:)`](writingoptions/issubset(of_)~fd5a80.md)
- [`remove(_:)`](writingoptions/remove(__)~429b14.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Writing Data to a File

- [`write(toFile:atomically:)`](write(tofile_atomically_)~b6f42a.md) — Writes the data object’s bytes to the file specified by a given path.
- [`write(toFile:options:)`](write(tofile_options_)~c29976.md) — Writes the data object’s bytes to the file specified by a given path.
- [`write(to:atomically:)`](write(to_atomically_)~8021e2.md) — Writes the data object’s bytes to the location specified by a given URL.
- [`write(to:options:)`](write(to_options_)~bb3d2b.md) — Writes the data object’s bytes to the location specified by a given URL.
