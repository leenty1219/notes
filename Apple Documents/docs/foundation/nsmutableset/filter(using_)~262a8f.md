---
title: "filter(using:)"
path: /documentation/foundation/nsmutableset/filter(using:)
url: https://developer.apple.com/documentation/foundation/nsmutableset/filter(using:)
kind: method
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# filter(using:)

*Instance Method*

Evaluates a given predicate against the set’s content and removes from the set those objects for which the predicate returns false.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func filter(using predicate: NSPredicate)
```

## Parameters

- `predicate`: A predicate.

## Discussion

The following example illustrates the use of this method.

```objc
NSMutableSet *mutableSet =
    [NSMutableSet setWithObjects:@"One", @"Two", @"Three", @"Four", nil];
NSPredicate *predicate =
    [NSPredicate predicateWithFormat:@"SELF beginswith 'T'"];
[mutableSet filterUsingPredicate:predicate];
// mutableSet contains (Two, Three)
```

## See Also

### Adding and removing entries

- [`add(_:)`](add(__)~29d7c7.md) — Adds a given object to the set, if it is not already a member.
- [`remove(_:)`](remove(__)~429b14.md) — Removes a given object from the set.
- [`removeAllObjects()`](removeallobjects().md) — Empties the set of all of its members.
- [`addObjects(from:)`](addobjects(from_)~01b8a0.md) — Adds to the set each object contained in a given array that is not already a member.
