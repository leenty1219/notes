---
title: "NSPersistentHistoryTokenKey"
path: /documentation/coredata/nspersistenthistorytokenkey
url: https://developer.apple.com/documentation/coredata/nspersistenthistorytokenkey
kind: var
module: Core Data
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# NSPersistentHistoryTokenKey

*Global Variable*

A user info key to identify the history token in persistent store remote change notifications.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
let NSPersistentHistoryTokenKey: String
```

## See Also

### User Info Dictionary Keys

- [`NSAffectedObjectsErrorKey`](nsaffectedobjectserrorkey.md) — The key for objects prompting an error.
- [`NSAffectedStoresErrorKey`](nsaffectedstoreserrorkey.md) — The key for stores prompting an error.
- [`NSDetailedErrorsKey`](nsdetailederrorskey.md) — If multiple validation errors occur in one operation, they are collected in an array and added with this key to the “top-level error” of the operation.
- [`NSDeletedObjectIDsKey`](nsdeletedobjectidskey.md) — A user info key to identify deleted object identifiers in notifications after saving a managed object context.
- [`NSInsertedObjectIDsKey`](nsinsertedobjectidskey.md) — A user info key to identify inserted object identifiers in notifications after saving a managed object context.
- [`NSInvalidatedObjectIDsKey`](nsinvalidatedobjectidskey.md) — A user info key to identify invalidated object identifiers in notifications after saving a managed object context.
- [`NSPersistentStoreURLKey`](nspersistentstoreurlkey.md) — A user info key to identify the store URL in persistent store remote change notifications.
- [`NSRefreshedObjectIDsKey`](nsrefreshedobjectidskey.md) — A user info key to identify refreshed object identifiers in notifications after saving a managed object context.
- [`NSUpdatedObjectIDsKey`](nsupdatedobjectidskey.md) — A user info key to identify updated object identifiers in notifications after saving a managed object context.
