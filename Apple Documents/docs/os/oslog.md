---
title: "OSLog"
path: /documentation/os/oslog
url: https://developer.apple.com/documentation/os/oslog
kind: class
module: os
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# OSLog

*Class*

A container of related log messages.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class OSLog
```

## Mentioned in

- [Generating Log Messages from Your Code](generating-log-messages-from-your-code.md)

## Overview

A log categorizes the messages you write and makes it easy to sort and filter them. Each log contains a subsystem and a category, which you define. A subsystem identifies a major functional area of your app, which you specify using reverse DNS notation, such as `com.your_company.your_subsystem_name`. A category segregates specific areas within a subsystem.

## Topics

### Creating a Log

- [`init(subsystem:category:)`](oslog/init(subsystem_category_)-17gyy~ccc904.md) — Creates a log using the specified subsystem and category.
- [`init(subsystem:category:)`](oslog/init(subsystem_category_)-72ghw~dc717b.md) — Creates a log using the specified subsystem and system-defined category.
- [`OSLog.Category`](oslog/category.md) — System-defined categories that identify well-known parts of your app.

### Getting the Shared Logs

- [`default`](oslog/default.md) — The shared default log.
- [`disabled`](oslog/disabled.md) — The shared disabled log.

### Getting Log Configuration

- [`isEnabled(type:)`](oslog/isenabled(type_)~505eb3.md) — Returns a Boolean value that indicates whether the log can write messages with the specified log type.
- [`signpostsEnabled`](oslog/signpostsenabled.md) — A Boolean value that indicates whether a log is able to use signpost logging.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a Logger

- [`init()`](logger/init().md) — Creates a logger that writes to the default subsystem.
- [`init(subsystem:category:)`](logger/init(subsystem_category_)~08ff51.md) — Creates a logger using the specified subsystem and category.
- [`init(_:)`](logger/init(__)~00a2b9.md) — Creates a logger that writes to the specified log.
