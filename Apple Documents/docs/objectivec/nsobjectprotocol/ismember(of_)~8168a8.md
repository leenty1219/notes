---
title: "isMember(of:)"
path: /documentation/objectivec/nsobjectprotocol/ismember(of:)
url: https://developer.apple.com/documentation/objectivec/nsobjectprotocol/ismember(of:)
kind: method
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# isMember(of:)

*Instance Method*

Returns a Boolean value that indicates whether the receiver is an instance of a given class.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func isMember(of aClass: AnyClass) -> Bool
```

## Parameters

- `aClass`: A class object representing the Objective-C class to be tested.

## Return Value

[`YES`](../yes.md) if the receiver is an instance of `aClass`, otherwise [`NO`](../no.md).

## Discussion

For example, in this code, [`isMember(of:)`](ismember(of_)~8168a8.md) would return [`NO`](../no.md):

```objc
NSMutableData *myData = [NSMutableData dataWithCapacity:30];
id anArchiver = [[NSArchiver alloc] initForWritingWithMutableData:myData];
if ([anArchiver isMemberOfClass:[NSCoder class]])
    ...
```

Class objects may be compiler-created objects but they still support the concept of membership. Thus, you can use this method to verify that the receiver is a specific Class object.

## See Also

### Testing Object Inheritance, Behavior, and Conformance

- [`isKind(of:)`](iskind(of_)~e11286.md) — Returns a Boolean value that indicates whether the receiver is an instance of given class or an instance of any class that inherits from that class.
- [`responds(to:)`](responds(to_)~cadf98.md) — Returns a Boolean value that indicates whether the receiver implements or inherits a method that can respond to a specified message.
- [`conforms(to:)`](conforms(to_)~d68fbd.md) — Returns a Boolean value that indicates whether the receiver conforms to a given protocol.
