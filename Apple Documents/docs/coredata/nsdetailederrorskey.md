---
title: "NSDetailedErrorsKey"
path: /documentation/coredata/nsdetailederrorskey
url: https://developer.apple.com/documentation/coredata/nsdetailederrorskey
kind: var
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSDetailedErrorsKey

*Global Variable*

If multiple validation errors occur in one operation, they are collected in an array and added with this key to the “top-level error” of the operation.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
let NSDetailedErrorsKey: String
```

## See Also

### User Info Dictionary Keys

- [`NSAffectedObjectsErrorKey`](nsaffectedobjectserrorkey.md) — The key for objects prompting an error.
- [`NSAffectedStoresErrorKey`](nsaffectedstoreserrorkey.md) — The key for stores prompting an error.
- [`NSDeletedObjectIDsKey`](nsdeletedobjectidskey.md) — A user info key to identify deleted object identifiers in notifications after saving a managed object context.
- [`NSInsertedObjectIDsKey`](nsinsertedobjectidskey.md) — A user info key to identify inserted object identifiers in notifications after saving a managed object context.
- [`NSInvalidatedObjectIDsKey`](nsinvalidatedobjectidskey.md) — A user info key to identify invalidated object identifiers in notifications after saving a managed object context.
- [`NSPersistentHistoryTokenKey`](nspersistenthistorytokenkey.md) — A user info key to identify the history token in persistent store remote change notifications.
- [`NSPersistentStoreURLKey`](nspersistentstoreurlkey.md) — A user info key to identify the store URL in persistent store remote change notifications.
- [`NSRefreshedObjectIDsKey`](nsrefreshedobjectidskey.md) — A user info key to identify refreshed object identifiers in notifications after saving a managed object context.
- [`NSUpdatedObjectIDsKey`](nsupdatedobjectidskey.md) — A user info key to identify updated object identifiers in notifications after saving a managed object context.
