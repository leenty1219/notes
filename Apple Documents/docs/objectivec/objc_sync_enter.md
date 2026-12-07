---
title: "objc_sync_enter"
path: /documentation/objectivec/objc_sync_enter
url: https://developer.apple.com/documentation/objectivec/objc_sync_enter
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# objc_sync_enter

*Function*

Begin synchronizing on ‘obj’.
Allocates recursive pthread_mutex associated with ‘obj’ if needed.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```occ
extern int objc_sync_enter(id obj);
```

## Parameters

- `obj`: The object to begin synchronizing on.

## Return Value

OBJC_SYNC_SUCCESS once lock is acquired.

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
