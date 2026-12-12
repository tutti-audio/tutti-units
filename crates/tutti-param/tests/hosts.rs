//! `Hosts`: the impls a node writes, forwarding included, coexist, and a key of one struct does
//! not address a type that does not host it.

use core::marker::PhantomData;

use tutti_param::{Hosts, ParamKey};
use tutti_units::{Hz, ParamId};

struct OscConfig;
struct SvfControls;

/// A struct hosts its own params where its key addresses it.
impl Hosts<OscConfig> for OscConfig {}
impl Hosts<SvfControls> for SvfControls {}

impl OscConfig {
    const FREQUENCY: ParamKey<OscConfig, Hz> = ParamKey::of("frequency");
}

/// A node built from a config.
struct OscNode<F>(PhantomData<F>);
impl<F> Hosts<OscConfig> for OscNode<F> {}

/// A kernel's node hosts the kernel's controls, named by a projection.
trait Kernel {
    type Controls;
}
struct SvfKernel;
impl Kernel for SvfKernel {
    type Controls = SvfControls;
}
struct KernelNode<K>(PhantomData<K>);
impl<K: Kernel> Hosts<K::Controls> for KernelNode<K> {}

/// A node that forwards to the inner node's params.
struct EqBandNode<F>(PhantomData<F>);
impl<F> Hosts<SvfControls> for EqBandNode<F> {}

/// A wrapper hosts what its inner node hosts.
struct Wrapper<N>(N);
impl<N: Hosts<D>, D> Hosts<D> for Wrapper<N> {}

/// What a key needs of the type it addresses.
fn address<D, U, T: Hosts<D>>(_: &T, key: ParamKey<D, U>) -> ParamId {
    key.id()
}

#[test]
fn a_struct_and_its_node_host_the_params_the_struct_declares() {
    let frequency = OscConfig::FREQUENCY;
    assert_eq!(address(&OscConfig, frequency), ParamId::of("frequency"));
    assert_eq!(
        address(&OscNode::<f32>(PhantomData), frequency),
        ParamId::of("frequency")
    );
}

#[test]
fn forwarding_impls_name_the_controls_a_node_hosts() {
    let cutoff = ParamKey::<SvfControls, Hz>::of("cutoff");
    let id = ParamId::of("cutoff");
    assert_eq!(address(&SvfControls, cutoff), id);
    assert_eq!(address(&KernelNode::<SvfKernel>(PhantomData), cutoff), id);
    assert_eq!(address(&EqBandNode::<f64>(PhantomData), cutoff), id);
    assert_eq!(
        address(&Wrapper(EqBandNode::<f64>(PhantomData)), cutoff),
        id
    );
    assert_eq!(
        address(
            &Wrapper(Wrapper(OscNode::<f32>(PhantomData))),
            OscConfig::FREQUENCY
        ),
        ParamId::of("frequency")
    );
}
