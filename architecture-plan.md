# Architecture Plan

## Goal

Convert Alarm to own the sensor it reports on. This will require changing several interfaces in the project, and use of a test double during unit tests.

## Deployed Configuration

```mermaid
flowchart LR
  interface[sensor trait]
  hw{{sensor hardware}}
  alarm --> interface --> sensor --> hw
```

## Testing Configuration

```mermaid
flowchart LR
  interface[sensor trait]
  double(sensor <br>test double)
  alarm --> interface --> double
  harness(test harness)
  harness --> alarm
  harness --> double
```

### Some reading on Test Doubles

* [Test Double at Martin Fowler (the most concise version)](https://martinfowler.com/bliki/TestDouble.html)
* [Test Double at Wikipedia](https://en.wikipedia.org/wiki/Test_double)
* [Test Double at xUnitPatterns](http://xunitpatterns.com/Test%20Double.html)

### Phil’s advice on using Test

* Do not use a “mocking framework”
  * Code test doubles for yourself
* Do not make multipurpose test doubles
  * Make small test doubles for specific uses
  * Keep the test doubles close to the code it tests
* Consider splitting up traits to keep your test doubles small
  * This also helps with the Interface Segregation Principal
* Plan to mostly use Stubs and, to a lesser degree, Spies
  * Stubs, especially, can be very small and focussed
  * Spies are a little more complex, as they need the recording mechanism
    * Spies may create ownership issues
      * Can be solved by holding the mocked/real item with a reference
      * Can be solved by returning the mocked/real item after usage
* Dummies are often used early in TDD (Z and O in ZOMBIES)
  * Dummies also used on “don't care” parameters
  * Having a dummy may be a hint that there is bad design
    * Why do you have any “don't care” parameters?
* Mocks tend to be used across messaging interfaces
  * Mocks are often a lot harder to build and reason about
  * Mocks become necessary when there is serious indirection
* Fakes are often very overblown and complex
  * Using a Fake may indicate your test double is doing too much
  * Using a Fake may indicate your test double has too many users

## end
