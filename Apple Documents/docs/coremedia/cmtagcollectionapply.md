---
title: "CMTagCollectionApply"
path: /documentation/coremedia/cmtagcollectionapply
url: https://developer.apple.com/documentation/coremedia/cmtagcollectionapply
kind: func
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CMTagCollectionApply

*Function*

Applies a function to all tags in a collection.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
extern void CMTagCollectionApply(CMTagCollectionRef tagCollection, CMTagCollectionApplierFunction applier, void *context);
```

## Parameters

- `tagCollection`: The tag collection to iterate over.
- `applier`: The callback function to call for each tag.
- `context`: A pointer passed to the `applier` as a parameter on each call.

## Discussion

> **Warning**
>
>  When applying a function to a mutable tag collection, modifying `tagCollection` in `applier` causes undefined behavior or a crash.

## See Also

### Iterating Over Tags

- [`CMTagCollectionApplyUntil`](cmtagcollectionapplyuntil.md) — Applies a Boolean function to tags in a collection, stopping when it returns true.
