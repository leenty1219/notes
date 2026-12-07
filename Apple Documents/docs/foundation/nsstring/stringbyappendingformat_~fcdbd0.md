---
title: "stringByAppendingFormat:"
path: /documentation/foundation/nsstring/stringbyappendingformat:
url: https://developer.apple.com/documentation/foundation/nsstring/stringbyappendingformat:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# stringByAppendingFormat:

*Instance Method*

Returns a string made by appending to the receiver a string constructed from a given format string and the following arguments.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
- (NSString *) stringByAppendingFormat:(NSString *) format;
```

## Parameters

- `format`: A format string. See [Formatting String Objects](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Strings/Articles/FormatStrings.html#//apple_ref/doc/uid/20000943) for more information. This value must not be `nil`.

  > **Important**
>
>  Raises an `NSInvalidArgumentException` if `format` is `nil`.

## Return Value

A string made by appending to the receiver a string constructed from `format` and the following arguments, in the manner of [`stringWithFormat:`](stringwithformat_~bb18ee.md).

## Discussion

Pass a comma-separated list of variadic arguments to substitute into `format`.

## See Also

### Combining Strings

- [`appending(_:)`](appending(__)~80bd31.md) — Returns a new string made by appending a given string to the receiver.
- [`padding(toLength:withPad:startingAt:)`](padding(tolength_withpad_startingat_)~8ec776.md) — Returns a new string formed from the receiver by either removing characters from the end, or by appending as many occurrences as necessary of a given pad string.
