---
title: "Observations"
path: /documentation/observation/observations
url: https://developer.apple.com/documentation/observation/observations
kind: struct
module: Observation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# Observations

*Structure*

An asynchronous sequence generated from a closure that tracks the transactional changes of `@Observable` types.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct Observations<Element, Failure> where Element : Sendable, Failure : Error
```

## Overview

`Observations` conforms to `AsyncSequence`, providing an intuitive and safe mechanism to track changes to types that are marked as `@Observable` by using Swift Concurrency to indicate transactional boundaries starting from the willSet of the first mutation to the next suspension point of the safe access.

## Topics

### Structures

- [`Observations.Iterator`](observations/iterator.md)

### Initializers

- [`init(_:)`](observations/init(__)~00a2b9.md) — Constructs an asynchronous sequence for a given closure by tracking changes of `@Observable` types.

### Type Methods

- [`untilFinished(_:)`](observations/untilfinished(__)~61eaac.md) — Constructs an asynchronous sequence for a given closure by tracking changes of `@Observable` types.

### Enumerations

- [`Observations.Iteration`](observations/iteration.md)

## Relationships

### Conforms To

- [`AsyncSequence`](../swift/asyncsequence.md) — A type that provides asynchronous, sequential, iterated access to its elements.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
