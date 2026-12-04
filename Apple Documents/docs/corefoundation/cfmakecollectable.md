---
title: "CFMakeCollectable"
path: /documentation/corefoundation/cfmakecollectable
url: https://developer.apple.com/documentation/corefoundation/cfmakecollectable
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMakeCollectable

*Function*

Makes a newly-allocated Core Foundation object eligible for garbage collection.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
extern CFTypeRefCFMakeCollectable(CFTypeRef cf);
```

## Parameters

- `cf`: A CFType object to make collectable. This value must not be `NULL`.

## Return Value

`cf`.

## Discussion

For more details, see Garbage Collection Programming Guide.

### Special Considerations

If `cf` is `NULL`, this will cause a runtime error and your application will crash.

## See Also

### Memory Management

- [`CFGetAllocator(_:)`](cfgetallocator(__)~87f604.md) — Returns the allocator used to allocate a Core Foundation object.
- [`CFGetRetainCount(_:)`](cfgetretaincount(__)~5593bf.md) — Returns the reference count of a Core Foundation object.
- [`CFRelease`](cfrelease.md) — Releases a Core Foundation object.
- [`CFRetain`](cfretain.md) — Retains a Core Foundation object.
