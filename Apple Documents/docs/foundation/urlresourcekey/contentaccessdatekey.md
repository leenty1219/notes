---
title: "contentAccessDateKey"
path: /documentation/foundation/urlresourcekey/contentaccessdatekey
url: https://developer.apple.com/documentation/foundation/urlresourcekey/contentaccessdatekey
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# contentAccessDateKey

*Type Property*

The time at which the resource was most recently accessed.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let contentAccessDateKey: URLResourceKey
```

## Discussion

This key corresponds to an [`NSDate`](../nsdate.md) value, or `nil` if the volume doesn’t support access dates.

> **Note**
>
>  Beginning in macOS 10.13, iOS 11, watchOS 4, tvOS 11, and later, [`contentAccessDateKey`](contentaccessdatekey.md) is read-write. Attempts to set a value for this file resource property on earlier systems are ignored.

When you set the [`contentAccessDateKey`](contentaccessdatekey.md) for a resource, also set [`contentModificationDateKey`](contentmodificationdatekey.md) in the same call to the [`setResourceValues(_:)`](../nsurl/setresourcevalues(__)~c85199.md) method. Otherwise, the file system may set the [`contentAccessDateKey`](contentaccessdatekey.md) value to the current [`contentModificationDateKey`](contentmodificationdatekey.md) value.

## See Also

### Other resource keys

- [`keysOfUnsetValuesKey`](keysofunsetvalueskey.md) — Key for the resource properties that have not been set after the [`setResourceValues(_:)`](../nsurl/setresourcevalues(__)~c85199.md) method returns an error, returned as an array of `NSString` objects.
- [`quarantinePropertiesKey`](quarantinepropertieskey.md)
- [`addedToDirectoryDateKey`](addedtodirectorydatekey.md) — The time at which the resource’s was created or renamed into or within its parent directory, returned as an `NSDate`. Inconsistent behavior may be observed when this attribute is requested on hard-linked items. This property is not suppo...
- [`attributeModificationDateKey`](attributemodificationdatekey.md) — The time at which the resource’s attributes were most recently modified, returned as an `NSDate` object if the volume supports attribute modification dates, or `nil` if attribute modification dates are unsupported (read-only).
- [`contentModificationDateKey`](contentmodificationdatekey.md) — The time at which the resource was most recently modified.
- [`creationDateKey`](creationdatekey.md) — The time at which the resource was created.
- [`customIconKey`](customiconkey.md) — The icon stored with the resource, returned as an `NSImage` object, or `nil` if the resource has no custom icon.
- [`documentIdentifierKey`](documentidentifierkey.md) — The document identifier returned as an `NSNumber` (read-only).
- [`effectiveIconKey`](effectiveiconkey.md) — The resource’s normal icon, returned as an `NSImage` object (read-only).
- [`generationIdentifierKey`](generationidentifierkey.md) — An opaque generation identifier, returned as an `id <NSCopying, NSCoding, NSObject>` (read-only)
- [`hasHiddenExtensionKey`](hashiddenextensionkey.md) — Key for determining whether the resource’s extension is normally removed from its localized name, returned as a Boolean `NSNumber` object (read-write).
- [`isExcludedFromBackupKey`](isexcludedfrombackupkey.md) — A key for indicating whether the system excludes the resource from all backups of app data.
- [`isExecutableKey`](isexecutablekey.md) — Key for determining whether the current process (as determined by the EUID) can execute the resource (if it is a file) or search the resource (if it is a directory), returned as a Boolean `NSNumber` object (read-only).
- [`isHiddenKey`](ishiddenkey.md) — Key for determining whether the resource is normally not displayed to users, returned as a Boolean `NSNumber` object (read-write).
- [`isReadableKey`](isreadablekey.md) — Key for determining whether the current process (as determined by the EUID) can read the resource, returned as a Boolean `NSNumber` object (read-only).
