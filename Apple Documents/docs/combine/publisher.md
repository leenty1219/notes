---
title: "Publisher"
path: /documentation/combine/publisher
url: https://developer.apple.com/documentation/combine/publisher
kind: protocol
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publisher

*Protocol*

Declares that a type can transmit a sequence of values over time.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
protocol Publisher<Output, Failure>
```

## Mentioned in

- [Processing Published Elements with Subscribers](processing-published-elements-with-subscribers.md)
- [Receiving and Handling Events with Combine](receiving-and-handling-events-with-combine.md)
- [Using Combine for Your App’s Asynchronous Code](using-combine-for-your-app-s-asynchronous-code.md)

## Overview

A publisher delivers elements to one or more [`Subscriber`](subscriber.md) instances. The subscriber’s [`Input`](subscriber/input.md) and [`Failure`](subscriber/failure.md) associated types must match the [`Output`](publisher/output.md) and [`Failure`](publisher/failure.md) types declared by the publisher. The publisher implements the [`receive(subscriber:)`](publisher/receive(subscriber_)~b67f69.md)method to accept a subscriber.

After this, the publisher can call the following methods on the subscriber:

- [`receive(subscription:)`](subscriber/receive(subscription_)~ff78dc.md): Acknowledges the subscribe request and returns a [`Subscription`](subscription.md) instance. The subscriber uses the subscription to demand elements from the publisher and can use it to cancel publishing.
- [`receive(_:)`](subscriber/receive(__)~3c79b9.md): Delivers one element from the publisher to the subscriber.
- [`receive(completion:)`](subscriber/receive(completion_)~1fb3fb.md): Informs the subscriber that publishing has ended, either normally or with an error.

Every `Publisher` must adhere to this contract for downstream subscribers to function correctly.

> **Tip**
>
> A Combine publisher fills a role similar to, but distinct from, the [`AsyncSequence`](../swift/asyncsequence.md) in the Swift standard library. A `Publisher` and an `AsyncSequence` both produce elements over time. However, the pull model in Combine uses a [`Subscriber`](subscriber.md) to request elements from a publisher, while Swift concurrency uses the `for`-`await`-`in` syntax to iterate over elements published by an `AsyncSequence`. Both APIs offer methods to modify the sequence by mapping or filtering elements, while only Combine provides time-based operations like [`debounce(for:scheduler:options:)`](publisher/debounce(for_scheduler_options_)~fa95d3.md) and [`throttle(for:scheduler:latest:)`](publisher/throttle(for_scheduler_latest_)~a28443.md), and combining operations like [`merge(with:)`](publisher/merge(with_)-7fk3a~07cf5b.md) and [`combineLatest(_:_:)`](publisher/combinelatest(____)-1n30g~3b1eef.md). To bridge the two approaches, the property [`values`](publisher/values-1dm9r.md) exposes a publisher’s elements as an `AsyncSequence`, allowing you to iterate over them with `for`-`await`-`in` rather than attaching a [`Subscriber`](subscriber.md).

### Using operators

Extensions on `Publisher` define a wide variety of *operators* that you compose to create sophisticated event-processing chains. Each operator returns a type that implements the [`Publisher`](publisher.md) protocol Most of these types exist as extensions on the [`Publishers`](publishers.md) enumeration. For example, the [`map(_:)`](publisher/map(__)-99evh~c25f95.md) operator returns an instance of [`Publishers.Map`](publishers/map.md).

Use operators to assemble a chain of republishers, optionally ending with a subscriber, that processes elements produced by upstream publishers. Each operator creates and configures an instance of a [`Publisher`](publisher.md) or [`Subscriber`](subscriber.md), and subscribes it to the publisher that you call the method on.

In the following example, a sequence publisher emits the integers 1, 2, 3, 4, and 5. A [`filter(_:)`](publisher/filter(__)~1c174b.md) operator creates a [`Publishers.Filter`](publishers/filter.md) publisher to only republish even values. A second operator creates a [`Subscribers.Sink`](subscribers/sink.md) subscriber to print out each value received. The sink subscriber automatically subscribes to the filter publisher, at which point the filter publisher subscribes to its upstream publisher, the sequence publisher.

```swift
let cancellable = [1, 2, 3, 4, 5].publisher
    .filter {
        $0 % 2 == 0
    }
    .sink {
        print ("Even number: \($0)")
    }
// Prints:
// Even number: 2
// Even number: 4
```

## Creating Your Own Publishers

Rather than implementing the `Publisher` protocol yourself, you can create your own publisher by using one of several types provided by the Combine framework:

- Use a concrete subclass of [`Subject`](subject.md), such as [`PassthroughSubject`](passthroughsubject.md), to publish values on-demand by calling its [`send(_:)`](subject/send(__)~7c4fd8.md) method.
- Use a [`CurrentValueSubject`](currentvaluesubject.md) to publish whenever you update the subject’s underlying value.
- Add the `@Published` annotation to a property of one of your own types. In doing so, the property gains a publisher that emits an event whenever the property’s value changes. See the [`Published`](published.md) type for an example of this approach.

## Topics

### Declaring supporting types

- [`Output`](publisher/output.md) — The kind of values published by this publisher.
- [`Failure`](publisher/failure.md) — The kind of errors this publisher might publish.

### Working with subscribers

- [`receive(subscriber:)`](publisher/receive(subscriber_)~b67f69.md) — Attaches the specified subscriber to this publisher.
- [`subscribe(_:)`](publisher/subscribe(__)-4u8kn~5b0d5c.md) — Attaches the specified subscriber to this publisher.
- [`subscribe(_:)`](publisher/subscribe(__)-3fk20~2ebec8.md) — Attaches the specified subject to this publisher.

### Mapping elements

- [`map(_:)`](publisher/map(__)-99evh~c25f95.md) — Transforms all elements from the upstream publisher with a provided closure.
- [`tryMap(_:)`](publisher/trymap(__)~008ea3.md) — Transforms all elements from the upstream publisher with a provided error-throwing closure.
- [`mapError(_:)`](publisher/maperror(__)~758f7d.md) — Converts any failure from the upstream publisher into a new error.
- [`replaceNil(with:)`](publisher/replacenil(with_)~e6414f.md) — Replaces nil elements in the stream with the provided element.
- [`scan(_:_:)`](publisher/scan(____)~29fb9b.md) — Transforms elements from the upstream publisher by providing the current element to a closure along with the last value returned by the closure.
- [`tryScan(_:_:)`](publisher/tryscan(____)~60e7ec.md) — Transforms elements from the upstream publisher by providing the current element to an error-throwing closure along with the last value returned by the closure.
- [`setFailureType(to:)`](publisher/setfailuretype(to_)~5ac4f4.md) — Changes the failure type declared by the upstream publisher.

### Filtering elements

- [`filter(_:)`](publisher/filter(__)~1c174b.md) — Republishes all elements that match a provided closure.
- [`tryFilter(_:)`](publisher/tryfilter(__)~02570b.md) — Republishes all elements that match a provided error-throwing closure.
- [`compactMap(_:)`](publisher/compactmap(__)~a27cf7.md) — Calls a closure with each received element and publishes any returned optional that has a value.
- [`tryCompactMap(_:)`](publisher/trycompactmap(__)~86953a.md) — Calls an error-throwing closure with each received element and publishes any returned optional that has a value.
- [`removeDuplicates()`](publisher/removeduplicates().md) — Publishes only elements that don’t match the previous element.
- [`removeDuplicates(by:)`](publisher/removeduplicates(by_)~678587.md) — Publishes only elements that don’t match the previous element, as evaluated by a provided closure.
- [`tryRemoveDuplicates(by:)`](publisher/tryremoveduplicates(by_)~30abc5.md) — Publishes only elements that don’t match the previous element, as evaluated by a provided error-throwing closure.
- [`replaceEmpty(with:)`](publisher/replaceempty(with_)~143f47.md) — Replaces an empty stream with the provided element.
- [`replaceError(with:)`](publisher/replaceerror(with_)~d133b3.md) — Replaces any errors in the stream with the provided element.

### Reducing elements

- [`collect()`](publisher/collect().md) — Collects all received elements, and emits a single array of the collection when the upstream publisher finishes.
- [`collect(_:)`](publisher/collect(__)~20b6f2.md) — Collects up to the specified number of elements, and then emits a single array of the collection.
- [`collect(_:options:)`](publisher/collect(__options_)~5ca492.md) — Collects elements by a given time-grouping strategy, and emits a single array of the collection.
- [`Publishers.TimeGroupingStrategy`](publishers/timegroupingstrategy.md) — A strategy for collecting received elements.
- [`ignoreOutput()`](publisher/ignoreoutput().md) — Ignores all upstream elements, but passes along the upstream publisher’s completion state (finished or failed).
- [`reduce(_:_:)`](publisher/reduce(____)~6df4b1.md) — Applies a closure that collects each element of a stream and publishes a final result upon completion.
- [`tryReduce(_:_:)`](publisher/tryreduce(____)~f11046.md) — Applies an error-throwing closure that collects each element of a stream and publishes a final result upon completion.

### Applying mathematical operations on elements

- [`count()`](publisher/count().md) — Publishes the number of elements received from the upstream publisher.
- [`max()`](publisher/max().md) — Publishes the maximum value received from the upstream publisher, after it finishes.
- [`max(by:)`](publisher/max(by_)~05d9c8.md) — Publishes the maximum value received from the upstream publisher, using the provided ordering closure.
- [`tryMax(by:)`](publisher/trymax(by_)~d1b795.md) — Publishes the maximum value received from the upstream publisher, using the provided error-throwing closure to order the items.
- [`min()`](publisher/min().md) — Publishes the minimum value received from the upstream publisher, after it finishes.
- [`min(by:)`](publisher/min(by_)~c443e0.md) — Publishes the minimum value received from the upstream publisher, after it finishes.
- [`tryMin(by:)`](publisher/trymin(by_)~a1f08d.md) — Publishes the minimum value received from the upstream publisher, using the provided error-throwing closure to order the items.

### Applying matching criteria to elements

- [`contains(_:)`](publisher/contains(__)~6f3567.md) — Publishes a Boolean value upon receiving an element equal to the argument.
- [`contains(where:)`](publisher/contains(where_)~646c7d.md) — Publishes a Boolean value upon receiving an element that satisfies the predicate closure.
- [`tryContains(where:)`](publisher/trycontains(where_)~87e183.md) — Publishes a Boolean value upon receiving an element that satisfies the throwing predicate closure.
- [`allSatisfy(_:)`](publisher/allsatisfy(__)~9bf685.md) — Publishes a single Boolean value that indicates whether all received elements pass a given predicate.
- [`tryAllSatisfy(_:)`](publisher/tryallsatisfy(__)~24c15c.md) — Publishes a single Boolean value that indicates whether all received elements pass a given error-throwing predicate.

### Applying sequence operations to elements

- [`drop(untilOutputFrom:)`](publisher/drop(untiloutputfrom_)~cdfc32.md) — Ignores elements from the upstream publisher until it receives an element from a second publisher.
- [`dropFirst(_:)`](publisher/dropfirst(__)~dcd204.md) — Omits the specified number of elements before republishing subsequent elements.
- [`drop(while:)`](publisher/drop(while_)~ca523a.md) — Omits elements from the upstream publisher until a given closure returns false, before republishing all remaining elements.
- [`tryDrop(while:)`](publisher/trydrop(while_)~01ec2c.md) — Omits elements from the upstream publisher until an error-throwing closure returns false, before republishing all remaining elements.
- [`append(_:)`](publisher/append(__)-1qb8d~85c567.md) — Appends a publisher’s output with the specified elements.
- [`append(_:)`](publisher/append(__)-69sdn~fc062b.md) — Appends a publisher’s output with the specified sequence.
- [`append(_:)`](publisher/append(__)-5yh02~64247c.md) — Appends the output of this publisher with the elements emitted by the given publisher.
- [`prepend(_:)`](publisher/prepend(__)-7wk5l~bd4c29.md) — Prefixes a publisher’s output with the specified values.
- [`prepend(_:)`](publisher/prepend(__)-v9sb~6368ab.md) — Prefixes a publisher’s output with the specified sequence.
- [`prepend(_:)`](publisher/prepend(__)-5dj9c~6d1a84.md) — Prefixes the output of this publisher with the elements emitted by the given publisher.
- [`prefix(_:)`](publisher/prefix(__)~0c90e3.md) — Republishes elements up to the specified maximum count.
- [`prefix(while:)`](publisher/prefix(while_)~c1b423.md) — Republishes elements while a predicate closure indicates publishing should continue.
- [`tryPrefix(while:)`](publisher/tryprefix(while_)~a1b000.md) — Republishes elements while an error-throwing predicate closure indicates publishing should continue.
- [`prefix(untilOutputFrom:)`](publisher/prefix(untiloutputfrom_)~422667.md) — Republishes elements until another publisher emits an element.

### Selecting specific elements

- [`first()`](publisher/first().md) — Publishes the first element of a stream, then finishes.
- [`first(where:)`](publisher/first(where_)~3ff63b.md) — Publishes the first element of a stream to satisfy a predicate closure, then finishes normally.
- [`tryFirst(where:)`](publisher/tryfirst(where_)~68d614.md) — Publishes the first element of a stream to satisfy a throwing predicate closure, then finishes normally.
- [`last()`](publisher/last().md) — Publishes the last element of a stream, after the stream finishes.
- [`last(where:)`](publisher/last(where_)~abb9e2.md) — Publishes the last element of a stream that satisfies a predicate closure, after upstream finishes.
- [`tryLast(where:)`](publisher/trylast(where_)~764777.md) — Publishes the last element of a stream that satisfies an error-throwing predicate closure, after the stream finishes.
- [`output(at:)`](publisher/output(at_)~3faadc.md) — Publishes a specific element, indicated by its index in the sequence of published elements.
- [`output(in:)`](publisher/output(in_)~4198fc.md) — Publishes elements specified by their range in the sequence of published elements.

### Collecting and republishing the latest elements from multiple publishers

- [`combineLatest(_:_:)`](publisher/combinelatest(____)-1n30g~3b1eef.md) — Subscribes to an additional publisher and invokes a closure upon receiving output from either publisher.
- [`combineLatest(_:)`](publisher/combinelatest(__)~8161ea.md) — Subscribes to an additional publisher and publishes a tuple upon receiving output from either publisher.
- [`combineLatest(_:_:_:)`](publisher/combinelatest(______)-6ekpz~c2ab0d.md) — Subscribes to two additional publishers and invokes a closure upon receiving output from any of the publishers.
- [`combineLatest(_:_:)`](publisher/combinelatest(____)-5crqg~27b198.md) — Subscribes to two additional publishers and publishes a tuple upon receiving output from any of the publishers.
- [`combineLatest(_:_:_:_:)`](publisher/combinelatest(________)~68c8ea.md) — Subscribes to three additional publishers and invokes a closure upon receiving output from any of the publishers.
- [`combineLatest(_:_:_:)`](publisher/combinelatest(______)-48buc~d67b1d.md) — Subscribes to three additional publishers and publishes a tuple upon receiving output from any of the publishers.

### Republishing elements from multiple publishers as an interleaved stream

- [`merge(with:)`](publisher/merge(with_)-7fk3a~07cf5b.md) — Combines elements from this publisher with those from another publisher of the same type, delivering an interleaved sequence of elements.
- [`merge(with:)`](publisher/merge(with_)-7qt71~6926a5.md) — Combines elements from this publisher with those from another publisher, delivering an interleaved sequence of elements.
- [`merge(with:_:)`](publisher/merge(with___)~d61a72.md) — Combines elements from this publisher with those from two other publishers, delivering an interleaved sequence of elements.
- [`merge(with:_:_:)`](publisher/merge(with_____)~8a7fb3.md) — Combines elements from this publisher with those from three other publishers, delivering an interleaved sequence of elements.
- [`merge(with:_:_:_:)`](publisher/merge(with_______)~8bdb11.md) — Combines elements from this publisher with those from four other publishers, delivering an interleaved sequence of elements.
- [`merge(with:_:_:_:_:)`](publisher/merge(with_________)~6334ae.md) — Combines elements from this publisher with those from five other publishers, delivering an interleaved sequence of elements.
- [`merge(with:_:_:_:_:_:)`](publisher/merge(with___________)~cb497b.md) — Combines elements from this publisher with those from six other publishers, delivering an interleaved sequence of elements.
- [`merge(with:_:_:_:_:_:_:)`](publisher/merge(with_____________)~6dfce7.md) — Combines elements from this publisher with those from seven other publishers, delivering an interleaved sequence of elements.

### Collecting and republishing the oldest unconsumed elements from multiple publishers

- [`zip(_:)`](publisher/zip(__)~0622b0.md) — Combines elements from another publisher and deliver pairs of elements as tuples.
- [`zip(_:_:)`](publisher/zip(____)-4xn21~fb95ae.md) — Combines elements from another publisher and delivers a transformed output.
- [`zip(_:_:)`](publisher/zip(____)-8d7k7~4a6f98.md) — Combines elements from two other publishers and delivers groups of elements as tuples.
- [`zip(_:_:_:)`](publisher/zip(______)-9yqi1~b03145.md) — Combines elements from two other publishers and delivers a transformed output.
- [`zip(_:_:_:)`](publisher/zip(______)-16rcy~a51950.md) — Combines elements from three other publishers and delivers groups of elements as tuples.
- [`zip(_:_:_:_:)`](publisher/zip(________)~14007d.md) — Combines elements from three other publishers and delivers a transformed output.

### Republishing elements by subscribing to new publishers

- [`flatMap(maxPublishers:_:)`](publisher/flatmap(maxpublishers___)-3k7z5~469371.md) — Transforms all elements from an upstream publisher into a new publisher up to a maximum number of publishers you specify.
- [`flatMap(maxPublishers:_:)`](publisher/flatmap(maxpublishers___)-qxf~bb1cab.md) — Transforms all elements from an upstream publisher into a new publisher up to a maximum number of publishers you specify.
- [`flatMap(maxPublishers:_:)`](publisher/flatmap(maxpublishers___)-hyb0~f82f85.md) — Transforms all elements from an upstream publisher into a new publisher up to a maximum number of publishers you specify.
- [`flatMap(maxPublishers:_:)`](publisher/flatmap(maxpublishers___)-4of8w~3a3ca4.md) — Transforms all elements from an upstream publisher into a new publisher up to a maximum number of publishers you specify.
- [`switchToLatest()`](publisher/switchtolatest()-453ht.md) — Republishes elements sent by the most recently received publisher.
- [`switchToLatest()`](publisher/switchtolatest()-1c51y.md) — Republishes elements sent by the most recently received publisher.
- [`switchToLatest()`](publisher/switchtolatest()-20v3t.md) — Republishes elements sent by the most recently received publisher.
- [`switchToLatest()`](publisher/switchtolatest()-9eb3r.md) — Republishes elements sent by the most recently received publisher.

### Handling errors

- [`assertNoFailure(_:file:line:)`](publisher/assertnofailure(__file_line_)~efde6f.md) — Raises a fatal error when its upstream publisher fails, and otherwise republishes all received input.
- [`catch(_:)`](publisher/catch(__)~691133.md) — Handles errors from an upstream publisher by replacing it with another publisher.
- [`tryCatch(_:)`](publisher/trycatch(__)~833552.md) — Handles errors from an upstream publisher by either replacing it with another publisher or throwing a new error.
- [`retry(_:)`](publisher/retry(__)~c7b8a1.md) — Attempts to recreate a failed subscription with the upstream publisher up to the number of times you specify.

### Controlling timing

- [`measureInterval(using:options:)`](publisher/measureinterval(using_options_)~edb879.md) — Measures and emits the time interval between events received from an upstream publisher.
- [`debounce(for:scheduler:options:)`](publisher/debounce(for_scheduler_options_)~fa95d3.md) — Publishes elements only after a specified time interval elapses between events.
- [`delay(for:tolerance:scheduler:options:)`](publisher/delay(for_tolerance_scheduler_options_)~63b2e5.md) — Delays delivery of all output to the downstream receiver by a specified amount of time on a particular scheduler.
- [`throttle(for:scheduler:latest:)`](publisher/throttle(for_scheduler_latest_)~a28443.md) — Publishes either the most-recent or first element published by the upstream publisher in the specified time interval.
- [`timeout(_:scheduler:options:customError:)`](publisher/timeout(__scheduler_options_customerror_)~5ff8df.md) — Terminates publishing if the upstream publisher exceeds the specified time interval without producing an element.

### Encoding and decoding

- [`encode(encoder:)`](publisher/encode(encoder_)~de12b2.md) — Encodes the output from upstream using a specified encoder.
- [`decode(type:decoder:)`](publisher/decode(type_decoder_)~ab72a5.md) — Decodes the output from the upstream using a specified decoder.

### Identifying properties with key paths

- [`map(_:)`](publisher/map(__)-6sm0a~9cee55.md) — Publishes the value of a key path.
- [`map(_:_:)`](publisher/map(____)~9d6e56.md) — Publishes the values of two key paths as a tuple.
- [`map(_:_:_:)`](publisher/map(______)~ad5175.md) — Publishes the values of three key paths as a tuple.

### Working with multiple subscribers

- [`multicast(_:)`](publisher/multicast(__)~21c383.md) — Applies a closure to create a subject that delivers elements to subscribers.
- [`multicast(subject:)`](publisher/multicast(subject_)~0342f3.md) — Provides a subject to deliver elements to multiple subscribers.
- [`share()`](publisher/share().md) — Shares the output of an upstream publisher with multiple subscribers.

### Buffering elements

- [`buffer(size:prefetch:whenFull:)`](publisher/buffer(size_prefetch_whenfull_)~8f20de.md) — Buffers elements received from an upstream publisher.
- [`Publishers.PrefetchStrategy`](publishers/prefetchstrategy.md) — A strategy for filling a buffer.
- [`Publishers.BufferingStrategy`](publishers/bufferingstrategy.md) — A strategy that handles exhaustion of a buffer’s capacity.

### Performing type erasure

- [`eraseToAnyPublisher()`](publisher/erasetoanypublisher().md) — Wraps this publisher with a type eraser.

### Specifying schedulers

- [`subscribe(on:options:)`](publisher/subscribe(on_options_)~94eba9.md) — Specifies the scheduler on which to perform subscribe, cancel, and request operations.
- [`receive(on:options:)`](publisher/receive(on_options_)~a478b9.md) — Specifies the scheduler on which to receive elements from the publisher.

### Adding explicit connectability

- [`makeConnectable()`](publisher/makeconnectable().md) — Creates a connectable wrapper around the publisher.

### Connecting simple subscribers

- [`assign(to:on:)`](publisher/assign(to_on_)~8f1ebe.md) — Assigns each element from a publisher to a property on an object.
- [`assign(to:)`](publisher/assign(to_)~3e14cc.md) — Republishes elements received from a publisher, by assigning them to a property marked as a publisher.
- [`sink(receiveCompletion:receiveValue:)`](publisher/sink(receivecompletion_receivevalue_)~5bc5d6.md) — Attaches a subscriber with closure-based behavior.
- [`sink(receiveValue:)`](publisher/sink(receivevalue_)~9741ad.md) — Attaches a subscriber with closure-based behavior to a publisher that never fails.

### Accessing elements asynchronously

- [`values`](publisher/values-1dm9r.md) — The elements produced by the publisher, as an asynchronous sequence.
- [`values`](publisher/values-v7nz.md) — The elements produced by the publisher, as a throwing asynchronous sequence.

### Debugging

- [`breakpoint(receiveSubscription:receiveOutput:receiveCompletion:)`](publisher/breakpoint(receivesubscription_receiveoutput_receivecompletion_)~f236ba.md) — Raises a debugger signal when a provided closure needs to stop the process in the debugger.
- [`breakpointOnError()`](publisher/breakpointonerror().md) — Raises a debugger signal upon receiving a failure.
- [`handleEvents(receiveSubscription:receiveOutput:receiveCompletion:receiveCancel:receiveRequest:)`](publisher/handleevents(receivesubscription_receiveoutput_receivecompletion_receivecancel_receiverequest_)~52294b.md) — Performs the specified closures when publisher events occur.
- [`print(_:to:)`](publisher/print(__to_)~d11cb8.md) — Prints log messages for all publishing events.

## Relationships

### Inherited By

- [`ConnectablePublisher`](connectablepublisher.md) — A publisher that provides an explicit means of connecting and canceling publication.
- [`Subject`](subject.md) — A publisher that exposes a method for outside callers to publish elements.

### Conforming Types

- [`AnyPublisher`](anypublisher.md) — A publisher that performs type erasure by wrapping another publisher.
- [`CurrentValueSubject`](currentvaluesubject.md) — A subject that wraps a single value and publishes a new element whenever the value changes.
- [`Deferred`](deferred.md) — A publisher that awaits subscription before running the supplied closure to create a publisher for the new subscriber.
- [`Empty`](empty.md) — A publisher that never publishes any values, and optionally finishes immediately.
- [`Fail`](fail.md) — A publisher that immediately terminates with the specified error.
- [`Future`](future.md) — A publisher that eventually produces a single value and then finishes or fails.
- [`Just`](just.md) — A publisher that emits an output to each subscriber just once, and then finishes.
- [`ObservableObjectPublisher`](observableobjectpublisher.md) — A publisher that publishes changes from observable objects.
- [`PassthroughSubject`](passthroughsubject.md) — A subject that broadcasts elements to downstream subscribers.
- [`Published.Publisher`](published/publisher.md) — A publisher for properties marked with the `@Published` attribute.
- [`Publishers.AllSatisfy`](publishers/allsatisfy.md) — A publisher that publishes a single Boolean value that indicates whether all received elements pass a given predicate.
- [`Publishers.AssertNoFailure`](publishers/assertnofailure.md) — A publisher that raises a fatal error upon receiving any failure, and otherwise republishes all received input.
- [`Publishers.Autoconnect`](publishers/autoconnect.md) — A publisher that automatically connects to an upstream connectable publisher.
- [`Publishers.Breakpoint`](publishers/breakpoint.md) — A publisher that raises a debugger signal when a provided closure needs to stop the process in the debugger.
- [`Publishers.Buffer`](publishers/buffer.md) — A publisher that buffers elements from an upstream publisher.
- [`Publishers.Catch`](publishers/catch.md) — A publisher that handles errors from an upstream publisher by replacing the failed publisher with another publisher.
- [`Publishers.Collect`](publishers/collect.md) — A publisher that buffers items.
- [`Publishers.CollectByCount`](publishers/collectbycount.md) — A publisher that buffers a maximum number of items.
- [`Publishers.CollectByTime`](publishers/collectbytime.md) — A publisher that buffers and periodically publishes its items.
- [`Publishers.CombineLatest`](publishers/combinelatest.md) — A publisher that receives and combines the latest elements from two publishers.
- [`Publishers.CombineLatest3`](publishers/combinelatest3.md) — A publisher that receives and combines the latest elements from three publishers.
- [`Publishers.CombineLatest4`](publishers/combinelatest4.md) — A publisher that receives and combines the latest elements from four publishers.
- [`Publishers.CompactMap`](publishers/compactmap.md) — A publisher that republishes all non-nil results of calling a closure with each received element.
- [`Publishers.Comparison`](publishers/comparison.md) — A publisher that republishes items from another publisher only if each new item is in increasing order from the previously-published item.
- [`Publishers.Concatenate`](publishers/concatenate.md) — A publisher that emits all of one publisher’s elements before those from another publisher.
- [`Publishers.Contains`](publishers/contains.md) — A publisher that emits a Boolean value when it receives a specific element from its upstream publisher.
- [`Publishers.ContainsWhere`](publishers/containswhere.md) — A publisher that emits a Boolean value upon receiving an element that satisfies the predicate closure.
- [`Publishers.Count`](publishers/count.md) — A publisher that publishes the number of elements received from the upstream publisher.
- [`Publishers.Debounce`](publishers/debounce.md) — A publisher that publishes elements only after a specified time interval elapses between events.
- [`Publishers.Decode`](publishers/decode.md) — A publisher that decodes elements received from an upstream publisher, using a given decoder.
- [`Publishers.Delay`](publishers/delay.md) — A publisher that delays delivery of elements and completion to the downstream receiver.
- [`Publishers.Drop`](publishers/drop.md) — A publisher that omits a specified number of elements before republishing later elements.
- [`Publishers.DropUntilOutput`](publishers/dropuntiloutput.md) — A publisher that ignores elements from the upstream publisher until it receives an element from second publisher.
- [`Publishers.DropWhile`](publishers/dropwhile.md) — A publisher that omits elements from an upstream publisher until a given closure returns false.
- [`Publishers.Encode`](publishers/encode.md) — A publisher that encodes elements received from an upstream publisher, using a given encoder.
- [`Publishers.Filter`](publishers/filter.md) — A publisher that republishes all elements that match a provided closure.
- [`Publishers.First`](publishers/first.md) — A publisher that publishes the first element of a stream, then finishes.
- [`Publishers.FirstWhere`](publishers/firstwhere.md) — A publisher that only publishes the first element of a stream to satisfy a predicate closure.
- [`Publishers.FlatMap`](publishers/flatmap.md) — A publisher that transforms elements from an upstream publisher into a new publisher.
- [`Publishers.HandleEvents`](publishers/handleevents.md) — A publisher that performs the specified closures when publisher events occur.
- [`Publishers.IgnoreOutput`](publishers/ignoreoutput.md) — A publisher that ignores all upstream elements, but passes along the upstream publisher’s completion state (finished or failed).
- [`Publishers.Last`](publishers/last.md) — A publisher that waits until after the stream finishes, and then publishes the last element of the stream.
- [`Publishers.LastWhere`](publishers/lastwhere.md) — A publisher that waits until after the stream finishes and then publishes the last element of the stream that satisfies a predicate closure.
- [`Publishers.MakeConnectable`](publishers/makeconnectable.md) — A publisher that provides explicit connectability to another publisher.
- [`Publishers.Map`](publishers/map.md) — A publisher that transforms all elements from the upstream publisher with a provided closure.
- [`Publishers.MapError`](publishers/maperror.md) — A publisher that converts any failure from the upstream publisher into a new error.
- [`Publishers.MapKeyPath`](publishers/mapkeypath.md) — A publisher that publishes the value of a key path.
- [`Publishers.MapKeyPath2`](publishers/mapkeypath2.md) — A publisher that publishes the values of two key paths as a tuple.
- [`Publishers.MapKeyPath3`](publishers/mapkeypath3.md) — A publisher that publishes the values of three key paths as a tuple.
- [`Publishers.MeasureInterval`](publishers/measureinterval.md) — A publisher that measures and emits the time interval between events received from an upstream publisher.
- [`Publishers.Merge`](publishers/merge.md) — A publisher created by applying the merge function to two upstream publishers.
- [`Publishers.Merge3`](publishers/merge3.md) — A publisher created by applying the merge function to three upstream publishers.
- [`Publishers.Merge4`](publishers/merge4.md) — A publisher created by applying the merge function to four upstream publishers.
- [`Publishers.Merge5`](publishers/merge5.md) — A publisher created by applying the merge function to five upstream publishers.
- [`Publishers.Merge6`](publishers/merge6.md) — A publisher created by applying the merge function to six upstream publishers.
- [`Publishers.Merge7`](publishers/merge7.md) — A publisher created by applying the merge function to seven upstream publishers.
- [`Publishers.Merge8`](publishers/merge8.md) — A publisher created by applying the merge function to eight upstream publishers.
- [`Publishers.MergeMany`](publishers/mergemany.md) — A publisher created by applying the merge function to an arbitrary number of upstream publishers.
- [`Publishers.Multicast`](publishers/multicast.md) — A publisher that uses a subject to deliver elements to multiple subscribers.
- [`Publishers.Output`](publishers/output.md) — A publisher that publishes elements specified by a range in the sequence of published elements.
- [`Publishers.PrefixUntilOutput`](publishers/prefixuntiloutput.md) — A publisher that republishes elements until another publisher emits an element.
- [`Publishers.PrefixWhile`](publishers/prefixwhile.md) — A publisher that republishes elements while a predicate closure indicates publishing should continue.
- [`Publishers.Print`](publishers/print.md) — A publisher that prints log messages for all publishing events, optionally prefixed with a given string.
- [`Publishers.ReceiveOn`](publishers/receiveon.md) — A publisher that delivers elements to its downstream subscriber on a specific scheduler.
- [`Publishers.Reduce`](publishers/reduce.md) — A publisher that applies a closure to all received elements and produces an accumulated value when the upstream publisher finishes.
- [`Publishers.RemoveDuplicates`](publishers/removeduplicates.md) — A publisher that publishes only elements that don’t match the previous element.
- [`Publishers.ReplaceEmpty`](publishers/replaceempty.md) — A publisher that replaces an empty stream with a provided element.
- [`Publishers.ReplaceError`](publishers/replaceerror.md) — A publisher that replaces any errors in the stream with a provided element.
- [`Publishers.Retry`](publishers/retry.md) — A publisher that attempts to recreate its subscription to a failed upstream publisher.
- [`Publishers.Scan`](publishers/scan.md) — A publisher that transforms elements from the upstream publisher by providing the current element to a closure along with the last value returned by the closure.
- [`Publishers.Sequence`](publishers/sequence.md) — A publisher that publishes a given sequence of elements.
- [`Publishers.SetFailureType`](publishers/setfailuretype.md) — A publisher that appears to send a specified failure type.
- [`Publishers.Share`](publishers/share.md) — A publisher that shares the output of an upstream publisher with multiple subscribers.
- [`Publishers.SubscribeOn`](publishers/subscribeon.md) — A publisher that receives elements from an upstream publisher on a specific scheduler.
- [`Publishers.SwitchToLatest`](publishers/switchtolatest.md) — A publisher that flattens nested publishers.
- [`Publishers.Throttle`](publishers/throttle.md) — A publisher that publishes either the most-recent or first element published by the upstream publisher in a specified time interval.
- [`Publishers.Timeout`](publishers/timeout.md) — A publisher that terminates publishing if the upstream publisher exceeds a specified time interval without producing an element.
- [`Publishers.TryAllSatisfy`](publishers/tryallsatisfy.md) — A publisher that publishes a single Boolean value that indicates whether all received elements pass a given error-throwing predicate.
- [`Publishers.TryCatch`](publishers/trycatch.md) — A publisher that handles errors from an upstream publisher by replacing the failed publisher with another publisher or producing a new error.
- [`Publishers.TryCompactMap`](publishers/trycompactmap.md) — A publisher that republishes all non-nil results of calling an error-throwing closure with each received element.
- [`Publishers.TryComparison`](publishers/trycomparison.md) — A publisher that republishes items from another publisher only if each new item is in increasing order from the previously-published item, and fails if the ordering logic throws an error.
- [`Publishers.TryContainsWhere`](publishers/trycontainswhere.md) — A publisher that emits a Boolean value upon receiving an element that satisfies the throwing predicate closure.
- [`Publishers.TryDropWhile`](publishers/trydropwhile.md) — A publisher that omits elements from an upstream publisher until a given error-throwing closure returns false.
- [`Publishers.TryFilter`](publishers/tryfilter.md) — A publisher that republishes all elements that match a provided error-throwing closure.
- [`Publishers.TryFirstWhere`](publishers/tryfirstwhere.md) — A publisher that only publishes the first element of a stream to satisfy a throwing predicate closure.
- [`Publishers.TryLastWhere`](publishers/trylastwhere.md) — A publisher that waits until after the stream finishes and then publishes the last element of the stream that satisfies an error-throwing predicate closure.
- [`Publishers.TryMap`](publishers/trymap.md) — A publisher that transforms all elements from the upstream publisher with a provided error-throwing closure.
- [`Publishers.TryPrefixWhile`](publishers/tryprefixwhile.md) — A publisher that republishes elements while an error-throwing predicate closure indicates publishing should continue.
- [`Publishers.TryReduce`](publishers/tryreduce.md) — A publisher that applies an error-throwing closure to all received elements and produces an accumulated value when the upstream publisher finishes.
- [`Publishers.TryRemoveDuplicates`](publishers/tryremoveduplicates.md) — A publisher that publishes only elements that don’t match the previous element, as evaluated by a provided error-throwing closure.
- [`Publishers.TryScan`](publishers/tryscan.md) — A publisher that transforms elements from the upstream publisher by providing the current element to a failable closure along with the last value returned by the closure.
- [`Publishers.Zip`](publishers/zip.md) — A publisher created by applying the zip function to two upstream publishers.
- [`Publishers.Zip3`](publishers/zip3.md) — A publisher created by applying the zip function to three upstream publishers.
- [`Publishers.Zip4`](publishers/zip4.md) — A publisher created by applying the zip function to four upstream publishers.
- [`Record`](record.md) — A publisher that allows for recording a series of inputs and a completion, for later playback to each subscriber.

## See Also

### Publishers

- [`Publishers`](publishers.md) — A namespace for types that serve as publishers.
- [`AnyPublisher`](anypublisher.md) — A publisher that performs type erasure by wrapping another publisher.
- [`Published`](published.md) — A type that publishes a property marked with an attribute.
- [`Cancellable`](cancellable.md) — A protocol indicating that an activity or action supports cancellation.
- [`AnyCancellable`](anycancellable.md) — A type-erasing cancellable object that executes a provided closure when canceled.
