use pclmm_math_sandbox::v2_math;
use pclmm_math_sandbox::v3_math;

fn main() {
    println!("--- AMM Math Sandbox ---");
 
    let r_x = 100.0;
    let r_y = 15000.0;
    let amount_in = 10.0;
    let fee = 0.003;

    println!(
        "V2 Simulation inputs: ReserveX={}, ReserveY={}, InX={}, Fee={}",
        r_x, r_y, amount_in, fee
    );

    let amount_out = v2_math::calculate_swap_output(r_x, r_y, amount_in, fee);
    println!("Swap Result: {} Y", amount_out);

    let l_depth = 1_000_000.0;
    let p_current = 1.0;
    let p_a = 0.99;
    let p_b = 1.01;

    println!(
        "V3 Simulation inputs: Liquidity={}, P_lower={}, P_upper={}",
        l_depth, p_a, p_b
    );

    let real_reserves = v3_math::calculate_real_reserves(l_depth,p_current, p_a, p_b);
    println!("Active Capital in Range: {}, {}", real_reserves.0, real_reserves.1  );
}
