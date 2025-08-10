use sysinfo::{System, Cpu};


fn main(){

    let mut sys = System::new_all();
    sys.refresh_all();

    let os_name = System::name().unwrap_or_else(|| "Unknown".to_string());
    let kernel_version = System::kernel_version().unwrap_or_else(|| "Unknown".to_string());
    let uptime = System::uptime();

    println!("OS: {}", os_name);
    println!("Kernel version: {}", kernel_version);
    println!("Uptime: {} seconds", uptime);
    println!("Total memory: {} MB", sys.total_memory() / 1024);
    println!("Used memory: {} MB", sys.used_memory() / 1024);

    println!("\nCPU Information:");
    for (i, cpu) in sys.cpus().iter().enumerate() {
        println!("  CPU {}: {}% usage", i, cpu.cpu_usage());
    }

    println!("\nProcesses:");
    for (pid, process) in sys.processes() {
        // Use {:?} to print OsStr safely
        println!("  [{}] {:?} - status: {:?}", pid, process.name(), process.status());
    }






}
