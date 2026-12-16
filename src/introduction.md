<p align="center">
  <img src="img/generated/stem-book.svg" alt="stem" width="304">
</p>

# Introduction

stem is a **S**imulation **T**oolbox for **E**lectric **M**achines written in
Rust. It provides building blocks for describing electrical machines,
calculating their properties and simulating their operation.

A machine's dimensions, materials and winding layout are useful in more than
one calculation. For example, the conductor and winding data can be used to
calculate phase resistance, and the same machine description can later serve
as input to a thermal model. Keeping these descriptions separate from the
models that use them lets you reuse the data and choose the assumptions
appropriate to each calculation.

## Why stem?

You can work with a single component, such as a winding, before defining the
rest of a machine. When a built-in component does not fit your design,
component traits let you supply your own implementation, for example a
custom slot geometry. Physical quantities carry their dimensions, so
you can specify a length in millimetres and retrieve it in metres. Material
properties can also depend on other quantities, such as copper resistivity
on temperature.

## About this book

This book shows how to turn engineering data into a machine description and
how to use that description. It assumes basic Rust and familiarity with
electrical machines. The linked API documentation covers individual types
and methods. The code in this book comes from a runnable companion crate
that is tested as part of the book build.

The framework has three layers:

1. **Machine descriptions** specify the geometry, materials and arrangement
   of the components. A description can already answer questions such as
   how much the rotor weighs or what the stator phase resistance is at a
   given winding temperature.
2. **Physical models** use the description to predict behaviour. Calculating
   electromagnetic torque, for example, requires a magnetic model.
3. **Applications** combine models and calculations to answer engineering
   questions, such as how long a loaded motor takes to start.

Part I covers the description layer. It builds the
[FLS-364 V1](machine_description.md) component by component, then shows how to
[save and reload it](serialization_and_deserialization.md). YAML is introduced
at that point. The [ecosystem overview](appendix/ecosystem.md) is a reference
for finding the crates behind each layer.

## Scope

The description layer supports radial-flux rotary machines and linear machines.
The tutorial focuses on a rotary machine with an inner rotor. The section on
[other configurations](machine_description/configurations.md) shows where
the same concepts apply to other designs.

## License

This book is licensed under the [MIT license](https://opensource.org/license/mit).
See each crate for its own license.
