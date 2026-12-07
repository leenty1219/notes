---
title: "padding(toLength:withPad:startingAt:)"
path: /documentation/foundation/nsstring/padding(tolength:withpad:startingat:)
url: https://developer.apple.com/documentation/foundation/nsstring/padding(tolength:withpad:startingat:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# padding(toLength:withPad:startingAt:)

*Instance Method*

Returns a new string formed from the receiver by either removing characters from the end, or by appending as many occurrences as necessary of a given pad string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func padding(toLength newLength: Int, withPad padString: String, startingAt padIndex: Int) -> String
```

## Parameters

- `newLength`: The new length for the receiver.
- `padString`: The string with which to extend the receiver.
- `padIndex`: The index in `padString` from which to start padding.

## Return Value

A new string formed from the receiver by either removing characters from the end, or by appending as many occurrences of `padString` as necessary.

## Discussion

Here are some examples of usage:

```objc
[@"abc" stringByPaddingToLength: 9 withString: @"." startingAtIndex:0];
    // Results in "abc......"
 
[@"abc" stringByPaddingToLength: 2 withString: @"." startingAtIndex:0];
    // Results in "ab"
 
[@"abc" stringByPaddingToLength: 9 withString: @". " startingAtIndex:1];
    // Results in "abc . . ."
    // Notice that the first character in the padding is " "
```

## See Also

### Combining Strings

- [`appendingFormat(_:_:)`](appendingformat(____)~baffbc.md)
- [`appending(_:)`](appending(__)~80bd31.md) — Returns a new string made by appending a given string to the receiver.
