//! Standalone console prototype for the bridge assembly encounter.
use std::io::{self, Write};

const ENCOUNTER_ID: &str = "encuentro.puente_despues_asamblea";
const DISCOVERIES: [&str; 3] = [
    "descubrimiento.grieta_43",
    "descubrimiento.ruta_silla_ruedas",
    "descubrimiento.cruce_temporal",
];
const CAPABILITIES: [&str; 2] = ["capacidad.leer_grietas", "capacidad.organizar_cruces"];
const RESOURCE: &str = "recurso.confianza_vecinal";

fn choose(prompt: &str, options: &[&str]) -> Option<usize> {
    loop {
        println!("\n{prompt}");
        for (i, option) in options.iter().enumerate() {
            println!("  {}. {option}", i + 1);
        }
        print!("Elige un número: ");
        let _ = io::stdout().flush();
        let mut input = String::new();
        if io::stdin().read_line(&mut input).ok()? == 0 {
            return None;
        }
        if let Ok(n) = input.trim().parse::<usize>()
            && (1..=options.len()).contains(&n)
        {
            return Some(n - 1);
        }
        println!("Entrada no válida; prueba otra vez.");
    }
}

fn play() -> Option<()> {
    let mut found = Vec::new();
    println!("\n=== Volver al puente después de la asamblea ===\n");
    println!(
        "La asamblea ya votó. Al caer la tarde, vuelves al puente viejo para explicar qué ocurrirá ahora."
    );
    println!(
        "Hugo, quien lo mantiene, te espera junto a una marca nueva. Rosa llega desde el embarcadero."
    );
    println!(
        "\nHugo: «La grieta cuarenta y tres creció desde la última revisión. No puedo prometer que aguante otra temporada.»"
    );
    println!(
        "Rosa: «La barca ayuda, pero no sube sillas de ruedas ni carros. Mi vecina Lola cruza a la clínica.»"
    );

    let first = choose(
        "¿Con quién empiezas?",
        &[
            "Hugo, responsable del puente",
            "Rosa, vecina que opera la barca",
        ],
    )?;
    if first == 0 {
        println!(
            "\nEntras en la mirada de Hugo. Acción: comparar la marca con el registro de mantenimiento."
        );
        println!(
            "Hugo te muestra una foto fechada y el cuaderno: la grieta 43 se alargó; el dato no dice cuándo fallará."
        );
        found.push(DISCOVERIES[0]);
        println!("Capacidad disponible en este ejemplo: {}.", CAPABILITIES[0]);
        let _ = choose(
            "¿Qué haces con el hallazgo?",
            &[
                "Pedir que anote qué sabe y qué aún no puede asegurar",
                "Concluir que el puente debe cerrarse para siempre",
            ],
        )?;
        println!("\nLuego escuchas a Rosa. Acción: recorrer con ella el acceso al embarcadero.");
        println!(
            "La rampa de la barca es empinada; puede llevar a algunas personas, pero no una silla de ruedas."
        );
        found.push(DISCOVERIES[1]);
        println!("Capacidad disponible en este ejemplo: {}.", CAPABILITIES[1]);
    } else {
        println!(
            "\nEntras en la mirada de Rosa. Acción: acompañarla por el acceso al embarcadero."
        );
        println!(
            "La barca ayuda a algunas personas, pero su rampa no permite subir una silla de ruedas ni un carro."
        );
        found.push(DISCOVERIES[1]);
        println!("Capacidad disponible en este ejemplo: {}.", CAPABILITIES[1]);
        let _ = choose(
            "¿Qué haces con el hallazgo?",
            &[
                "Preguntar quién queda fuera y registrar el límite",
                "Decir que la barca resuelve el cruce para todo el mundo",
            ],
        )?;
        println!(
            "\nDespués revisas el puente con Hugo. Acción: comparar la marca con el registro de mantenimiento."
        );
        println!("La grieta 43 se alargó desde la revisión; no hay una fecha cierta de fallo.");
        found.push(DISCOVERIES[0]);
        println!("Capacidad disponible en este ejemplo: {}.", CAPABILITIES[0]);
    }

    println!(
        "\nRosa propone coordinar viajes mientras se prepara una reparación. Hugo pregunta quién comprobará que el acceso provisional sirve."
    );
    println!("Lola manda un mensaje: «No decidan por mí sin contarme cómo llego a la clínica».");
    println!(
        "\nLa conversación permite una prueba temporal de cruces accesibles, coordinada con Lola y revisada por Hugo."
    );
    found.push(DISCOVERIES[2]);
    let choice = choose(
        "¿Qué acuerdo llevas a la siguiente asamblea?",
        &[
            "Cerrar el puente durante seis semanas y organizar transporte accesible durante las obras",
            "Mantenerlo abierto con paso limitado mientras se inspecciona y se acuerda un cierre seguro",
            "Posponer la decisión hasta tener una inspección y una ruta accesible propuestas",
        ],
    )?;
    println!(
        "\n--- Consecuencias visibles (escenario ficticio; no es un resultado de la campaña) ---"
    );
    match choice {
        0 => println!(
            "Hugo puede iniciar la reparación ya. Rosa coordina un servicio accesible; la ruta habitual queda interrumpida y Lola pide confirmar horarios."
        ),
        1 => println!(
            "La ruta habitual sigue abierta por ahora. Hugo supervisa el paso; Rosa y Lola reportan cada día si la alternativa accesible funciona. La incertidumbre continúa."
        ),
        _ => println!(
            "La asamblea obtiene tiempo para comparar opciones. Hugo prepara la inspección y Rosa, Lola y otras personas diseñan una ruta; la grieta sigue bajo vigilancia."
        ),
    }
    println!(
        "\nNo hay respuesta perfecta: cambian los plazos, los riesgos y quién carga con el esfuerzo."
    );
    println!(
        "\n--- Datos para integración (solo IDs observados; progreso decide concesiones y gastos) ---"
    );
    println!("encuentro: {ENCOUNTER_ID}");
    println!("descubrimientos: {}", found.join(", "));
    println!(
        "recurso de ejemplo: {RESOURCE} (solicitud de registrar confianza; no se concede aquí)"
    );
    println!(
        "capacidades de ejemplo: {}, {} (disponibles; no se consumen aquí)",
        CAPABILITIES[0], CAPABILITIES[1]
    );
    println!(
        "decisión: {}",
        [
            "decision.cierre_con_transporte",
            "decision.paso_limitado_inspeccion",
            "decision.esperar_plan"
        ][choice]
    );
    println!(
        "Un reintento emite los mismos IDs; la capa de progreso debe deduplicar premios por encuentro y decidir cualquier gasto."
    );
    Some(())
}

fn main() {
    while play().is_some() {
        if choose(
            "¿Quieres probar otra ruta?",
            &["Sí, empezar de nuevo", "No, salir"],
        ) != Some(0)
        {
            break;
        }
    }
}
