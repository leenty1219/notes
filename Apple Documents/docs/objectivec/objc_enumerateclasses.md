---
title: "objc_enumerateClasses"
path: /documentation/objectivec/objc_enumerateclasses
url: https://developer.apple.com/documentation/objectivec/objc_enumerateclasses
kind: func
module: Objective-C Runtime
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# objc_enumerateClasses

*Function*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```occ
extern void objc_enumerateClasses(const void *image, const char *namePrefix, Protocol *conformingTo, Class subclassing, void (^)(Class, _Bool *)block);
```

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
