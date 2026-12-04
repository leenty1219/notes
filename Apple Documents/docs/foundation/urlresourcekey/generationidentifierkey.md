---
title: "generationIdentifierKey"
path: /documentation/foundation/urlresourcekey/generationidentifierkey
url: https://developer.apple.com/documentation/foundation/urlresourcekey/generationidentifierkey
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# generationIdentifierKey

*Type Property*

An opaque generation identifier, returned as an `id <NSCopying, NSCoding, NSObject>` (read-only)

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let generationIdentifierKey: URLResourceKey
```

## Discussion

The generation identifier can be compared using isEqual: to determine if the data in a document has been modified. For URLs which refer to the same file inode, the generation identifier changes when the data in the file’s data fork is changed. Changes to extended attributes or other file system metadata do not change the identifier. For URLs which refer to the same directory inode, the generation identifier changes when direct children of that directory are added, removed or renamed. Changes to the data of the direct children of that directory does not change the generation identifier. The  identifier persists across system restarts. It is tied to a specific document on a specific volume and is not transferred when the document is copied to another volume. This property is not supported by all volumes.

## See Also

### Other resource keys

- [`keysOfUnsetValuesKey`](keysofunsetvalueskey.md) — Key for the resource properties that have not been set after the [`setResourceValues(_:)`](../nsurl/setresourcevalues(__)~c85199.md) method returns an error, returned as an array of `NSString` objects.
- [`quarantinePropertiesKey`](quarantinepropertieskey.md)
- [`addedToDirectoryDateKey`](addedtodirectorydatekey.md) — The time at which the resource’s was created or renamed into or within its parent directory, returned as an `NSDate`. Inconsistent behavior may be observed when this attribute is requested on hard-linked items. This property is not suppo...
- [`attributeModificationDateKey`](attributemodificationdatekey.md) — The time at which the resource’s attributes were most recently modified, returned as an `NSDate` object if the volume supports attribute modification dates, or `nil` if attribute modification dates are unsupported (read-only).
- [`contentAccessDateKey`](contentaccessdatekey.md) — The time at which the resource was most recently accessed.
- [`contentModificationDateKey`](contentmodificationdatekey.md) — The time at which the resource was most recently modified.
- [`creationDateKey`](creationdatekey.md) — The time at which the resource was created.
- [`customIconKey`](customiconkey.md) — The icon stored with the resource, returned as an `NSImage` object, or `nil` if the resource has no custom icon.
- [`documentIdentifierKey`](documentidentifierkey.md) — The document identifier returned as an `NSNumber` (read-only).
- [`effectiveIconKey`](effectiveiconkey.md) — The resource’s normal icon, returned as an `NSImage` object (read-only).
- [`hasHiddenExtensionKey`](hashiddenextensionkey.md) — Key for determining whether the resource’s extension is normally removed from its localized name, returned as a Boolean `NSNumber` object (read-write).
- [`isExcludedFromBackupKey`](isexcludedfrombackupkey.md) — A key for indicating whether the system excludes the resource from all backups of app data.
- [`isExecutableKey`](isexecutablekey.md) — Key for determining whether the current process (as determined by the EUID) can execute the resource (if it is a file) or search the resource (if it is a directory), returned as a Boolean `NSNumber` object (read-only).
- [`isHiddenKey`](ishiddenkey.md) — Key for determining whether the resource is normally not displayed to users, returned as a Boolean `NSNumber` object (read-write).
- [`isReadableKey`](isreadablekey.md) — Key for determining whether the current process (as determined by the EUID) can read the resource, returned as a Boolean `NSNumber` object (read-only).
