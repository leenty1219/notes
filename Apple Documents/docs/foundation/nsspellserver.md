---
title: "NSSpellServer"
path: /documentation/foundation/nsspellserver
url: https://developer.apple.com/documentation/foundation/nsspellserver
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSSpellServer

*Class*

A server that your app uses to provide a spell checker service to other apps running in the system.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class NSSpellServer
```

## Overview

A **service provider** is an application that declares its availability in a standard way, so that any other applications that wish to use it can do so. If you build a spelling checker that makes use of the [`NSSpellServer`](nsspellserver.md) class and list it as an available service, then users of any application that makes use of [`NSSpellChecker`](../appkit/nsspellchecker.md) or includes a Services menu will see your spelling checker as one of the available dictionaries.

## Topics

### Configuring Spelling Servers

- [`delegate`](nsspellserver/delegate.md) — Returns the receiver’s delegate.

### Providing Spelling Services

- [`registerLanguage(_:byVendor:)`](nsspellserver/registerlanguage(__byvendor_)~ef7979.md) — Notifies the receiver of a language your spelling checker can check.
- [`run()`](nsspellserver/run().md) — Causes the receiver to start listening for spell-checking requests.

### Managing the Spell-Checking Process

- [`isWord(inUserDictionaries:caseSensitive:)`](nsspellserver/isword(inuserdictionaries_casesensitive_)~ff7901.md) — Indicates whether a given word is in the user’s list of learned words or the document’s list of words to ignore.

### Constants

- [Grammatical-Analysis Details](grammatical-analysis-details.md) — These constants are used as the keys in the outDetails dictionaries returned by [`NSSpellServer`](nsspellserver.md) and [`checkGrammar(of:startingAt:language:wrap:inSpellDocumentWithTag:details:)`](../appkit/nsspellchecker/checkgrammar(o...

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Spelling and Grammar

- [`NSSpellServerDelegate`](nsspellserverdelegate.md) — The optional methods implemented by the delegate of a spell server.
