---
title: "NSObjectProtocol"
path: /documentation/objectivec/nsobjectprotocol
url: https://developer.apple.com/documentation/objectivec/nsobjectprotocol
kind: protocol
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# NSObjectProtocol

*Protocol*

The group of methods that are fundamental to all Objective-C objects.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
protocol NSObjectProtocol
```

## Overview

> **Note**
>
>  This protocol is imported into Swift with the name `NSObjectProtocol`.

An object that conforms to this protocol can be considered a first-class object. Such an object can be asked about its:

- Class, and the place of its class in the inheritance hierarchy.
- Conformance to protocols.
- Ability to respond to a particular message.

The Cocoa root class [`NSObject`](nsobject-swift.class.md) adopts this protocol, so all objects inheriting from [`NSObject`](nsobject-swift.class.md) have the features described by this protocol.

## Topics

### Identifying Classes

- [`superclass`](nsobjectprotocol/superclass.md) — Returns the class object for the receiver’s superclass.

### Identifying and Comparing Objects

- [`isEqual(_:)`](nsobjectprotocol/isequal(__)~bb77a6.md) — Returns a Boolean value that indicates whether the receiver and a given object are equal.
- [`hash`](nsobjectprotocol/hash.md) — Returns an integer that can be used as a table address in a hash table structure.
- [`self()`](nsobjectprotocol/self().md) — Returns the receiver.

### Testing Object Inheritance, Behavior, and Conformance

- [`isKind(of:)`](nsobjectprotocol/iskind(of_)~e11286.md) — Returns a Boolean value that indicates whether the receiver is an instance of given class or an instance of any class that inherits from that class.
- [`isMember(of:)`](nsobjectprotocol/ismember(of_)~8168a8.md) — Returns a Boolean value that indicates whether the receiver is an instance of a given class.
- [`responds(to:)`](nsobjectprotocol/responds(to_)~cadf98.md) — Returns a Boolean value that indicates whether the receiver implements or inherits a method that can respond to a specified message.
- [`conforms(to:)`](nsobjectprotocol/conforms(to_)~d68fbd.md) — Returns a Boolean value that indicates whether the receiver conforms to a given protocol.

### Describing Objects

- [`description`](nsobjectprotocol/description.md) — A textual representation of the receiver.
- [`debugDescription`](nsobjectprotocol/debugdescription.md) — A textual representation of the receiver to use with a debugger.

### Sending Messages

- [`perform(_:)`](nsobjectprotocol/perform(__)~91d546.md) — Sends a specified message to the receiver and returns the result of the message.
- [`perform(_:with:)`](nsobjectprotocol/perform(__with_)~4cb6fa.md) — Sends a message to the receiver with an object as the argument.
- [`perform(_:with:with:)`](nsobjectprotocol/perform(__with_with_)~c0d409.md) — Sends a message to the receiver with two objects as arguments.

### Identifying Proxies

- [`isProxy()`](nsobjectprotocol/isproxy().md) — Returns a Boolean value that indicates whether the receiver does not descend from [`NSObject`](nsobject-swift.class.md).

## Relationships

### Conforming Types

- [`NSObject`](nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.
