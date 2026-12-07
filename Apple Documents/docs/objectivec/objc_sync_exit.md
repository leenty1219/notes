---
title: "objc_sync_exit"
path: /documentation/objectivec/objc_sync_exit
url: https://developer.apple.com/documentation/objectivec/objc_sync_exit
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# objc_sync_exit

*Function*

End synchronizing on ‘obj’.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```occ
extern int objc_sync_exit(id obj);
```

## Parameters

- `obj`: The object to end synchronizing on.

## Return Value

OBJC_SYNC_SUCCESS or OBJC_SYNC_NOT_OWNING_THREAD_ERROR

## See Also

### Functions

- [`class_createInstanceFromZone`](class_createinstancefromzone.md) *(deprecated)*
- [`class_lookupMethod(_:_:)`](class_lookupmethod(____)~ec4d2f.md) *(deprecated)*
- [`class_respondsToMethod(_:_:)`](class_respondstomethod(____)~172df3.md) *(deprecated)*
- [`NXCompareHashTables`](nxcomparehashtables.md) *(deprecated)*
- [`NXCopyHashTable`](nxcopyhashtable.md) *(deprecated)*
- [`NXCountHashTable`](nxcounthashtable.md) *(deprecated)*
- [`NXCreateHashTable`](nxcreatehashtable.md) *(deprecated)*
- [`NXCreateHashTableFromZone`](nxcreatehashtablefromzone.md) *(deprecated)*
- [`NXEmptyHashTable`](nxemptyhashtable.md) *(deprecated)*
- [`NXFreeHashTable`](nxfreehashtable.md) *(deprecated)*
- [`NXHashGet`](nxhashget.md) *(deprecated)*
- [`NXHashInsert`](nxhashinsert.md) *(deprecated)*
- [`NXHashInsertIfAbsent`](nxhashinsertifabsent.md) *(deprecated)*
- [`NXHashMember`](nxhashmember.md) *(deprecated)*
- [`NXHashRemove`](nxhashremove.md) *(deprecated)*
