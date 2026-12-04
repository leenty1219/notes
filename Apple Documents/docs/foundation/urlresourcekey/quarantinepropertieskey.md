---
title: "quarantinePropertiesKey"
path: /documentation/foundation/urlresourcekey/quarantinepropertieskey
url: https://developer.apple.com/documentation/foundation/urlresourcekey/quarantinepropertieskey
kind: property
module: Foundation
platforms: "macOS 10.10+"
---

# quarantinePropertiesKey

*Type Property*

**Availability:** macOS 10.10+

```swift
static let quarantinePropertiesKey: URLResourceKey
```

## See Also

### Related Documentation

- [`kLSQuarantineAgentNameKey`](../../coreservices/klsquarantineagentnamekey.md) — The app name of the quarantining agent.
- [`kLSQuarantineAgentBundleIdentifierKey`](../../coreservices/klsquarantineagentbundleidentifierkey.md) — The bundle identifier of the quarantining agent.
- [`kLSQuarantineTimeStampKey`](../../coreservices/klsquarantinetimestampkey.md) — The date and time of the item's quarantine.
- [`kLSQuarantineTypeKey`](../../coreservices/klsquarantinetypekey.md) — A symbolic string identifying the reason for the quarantine.
- [`kLSQuarantineOriginURLKey`](../../coreservices/klsquarantineoriginurlkey.md) — The URL of the resource originally hosting the quarantined item.
- [`kLSQuarantineDataURLKey`](../../coreservices/klsquarantinedataurlkey.md) — The actual URL of the quarantined item.

### Other resource keys

- [`keysOfUnsetValuesKey`](keysofunsetvalueskey.md) — Key for the resource properties that have not been set after the [`setResourceValues(_:)`](../nsurl/setresourcevalues(__)~c85199.md) method returns an error, returned as an array of `NSString` objects.
- [`addedToDirectoryDateKey`](addedtodirectorydatekey.md) — The time at which the resource’s was created or renamed into or within its parent directory, returned as an `NSDate`. Inconsistent behavior may be observed when this attribute is requested on hard-linked items. This property is not suppo...
- [`attributeModificationDateKey`](attributemodificationdatekey.md) — The time at which the resource’s attributes were most recently modified, returned as an `NSDate` object if the volume supports attribute modification dates, or `nil` if attribute modification dates are unsupported (read-only).
- [`contentAccessDateKey`](contentaccessdatekey.md) — The time at which the resource was most recently accessed.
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
