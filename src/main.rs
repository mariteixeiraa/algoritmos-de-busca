use std::time::Instant;

// =====================================================
// BUSCAS (i32)
// =====================================================

/// Busca sequencial simples - sempre percorre todo o vetor
fn busca_sequencial_simples(vetor: &[i32], alvo: i32) -> (Option<usize>, usize) {
    let mut operacoes = 0;
    let mut resultado = None;

    for i in 0..vetor.len() {
        operacoes += 1;
        if vetor[i] == alvo {
            resultado = Some(i);
            // continua até o fim
        }
    }

    (resultado, operacoes)
}

/// Busca sequencial com interrupção antecipada
fn busca_sequencial_interrompida(vetor: &[i32], alvo: i32) -> (Option<usize>, usize) {
    let mut operacoes = 0;

    for i in 0..vetor.len() {
        operacoes += 1;
        if vetor[i] == alvo {
            return (Some(i), operacoes);
        }
    }

    (None, operacoes)
}

/// Gera um vetor com valores de 1 até n
fn gerar_vetor(tamanho: usize) -> Vec<i32> {
    (1..=tamanho as i32).collect()
}

// =====================================================
// EXPERIMENTO PRINCIPAL (comparação)
// =====================================================

fn executar_experimento(tamanho: usize, alvo: i32) {
    let vetor = gerar_vetor(tamanho);

    println!("\n{}", "=".repeat(60));
    println!("Tamanho do vetor: {}", tamanho);
    println!("Elemento procurado: {}", alvo);
    println!("{}", "-".repeat(60));

    // Busca Sequencial Simples
    let inicio = Instant::now();
    let (resultado1, ops1) = busca_sequencial_simples(&vetor, alvo);
    let tempo1 = inicio.elapsed();

    println!("\n📌 BUSCA SEQUENCIAL SIMPLES:");
    println!(" Resultado: {:?}", resultado1);
    println!(" Operações: {}", ops1);
    println!(" Tempo: {:?}", tempo1);

    // Busca Sequencial com Interrupção
    let inicio = Instant::now();
    let (resultado2, ops2) = busca_sequencial_interrompida(&vetor, alvo);
    let tempo2 = inicio.elapsed();

    println!("\n📌 BUSCA SEQUENCIAL COM INTERRUPÇÃO:");
    println!(" Resultado: {:?}", resultado2);
    println!(" Operações: {}", ops2);
    println!(" Tempo: {:?}", tempo2);

    // Análise Comparativa
    println!("\n📊 ANÁLISE COMPARATIVA:");
    println!(
        " Diferença de operações: {} operações",
        ops1.saturating_sub(ops2)
    );

    if tempo1 > tempo2 {
        println!(" Algoritmo com interrupção foi mais rápido");
    } else if tempo2 > tempo1 {
        println!(" Algoritmo simples foi mais rápido (variação normal de tempo)");
    } else {
        println!(" Tempos praticamente iguais");
    }

    println!("{}", "=".repeat(60));
}

// =====================================================
// PASSO 7.1 — BUSCAS MÚLTIPLAS (1000 buscas)
// =====================================================

fn experimento_buscas_multiplas(tamanho: usize, num_buscas: usize) {
    let vetor = gerar_vetor(tamanho);

    println!("\n{}", "=".repeat(60));
    println!("🔁 EXPERIMENTO 7.1: BUSCAS MÚLTIPLAS");
    println!("Tamanho do vetor: {}", tamanho);
    println!("Número de buscas: {}", num_buscas);
    println!("{}", "-".repeat(60));

    // Busca simples (tempo total)
    let inicio = Instant::now();
    for i in 0..num_buscas {
        let alvo = (i % tamanho) as i32 + 1; // alvos variando de 1..tamanho
        let _ = busca_sequencial_simples(&vetor, alvo);
    }
    let tempo_simples = inicio.elapsed();

    // Busca interrompida (tempo total)
    let inicio = Instant::now();
    for i in 0..num_buscas {
        let alvo = (i % tamanho) as i32 + 1;
        let _ = busca_sequencial_interrompida(&vetor, alvo);
    }
    let tempo_interrompida = inicio.elapsed();

    println!("Tempo total (simples): {:?}", tempo_simples);
    println!("Tempo total (interrompida): {:?}", tempo_interrompida);
    println!("{}", "=".repeat(60));
}

// =====================================================
// EXERCÍCIO 1 — BUSCAR STRINGS
// =====================================================

fn busca_sequencial_simples_str(vetor: &[String], alvo: &str) -> (Option<usize>, usize) {
    let mut operacoes = 0;
    let mut resultado = None;

    for i in 0..vetor.len() {
        operacoes += 1;
        if vetor[i] == alvo {
            resultado = Some(i);
        }
    }

    (resultado, operacoes)
}

fn busca_sequencial_interrompida_str(vetor: &[String], alvo: &str) -> (Option<usize>, usize) {
    let mut operacoes = 0;

    for i in 0..vetor.len() {
        operacoes += 1;
        if vetor[i] == alvo {
            return (Some(i), operacoes);
        }
    }

    (None, operacoes)
}

fn teste_ex1_busca_strings() {
    println!("\n EXERCÍCIO 1 — Busca de strings");

    let nomes = vec![
        "ana".to_string(),
        "bia".to_string(),
        "mari".to_string(),
        "joao".to_string(),
        "mari".to_string(),
    ];

    let (r1, o1) = busca_sequencial_simples_str(&nomes, "mari");
    let (r2, o2) = busca_sequencial_interrompida_str(&nomes, "mari");

    println!("Simples -> resultado: {:?}, ops: {}", r1, o1);
    println!("Interrompida -> resultado: {:?}, ops: {}", r2, o2);
}

// =====================================================
// EXERCÍCIO 2 — CONTAR OCORRÊNCIAS
// =====================================================

fn contar_ocorrencias_i32(vetor: &[i32], alvo: i32) -> (usize, usize) {
    let mut operacoes = 0;
    let mut contagem = 0;

    for &x in vetor {
        operacoes += 1;
        if x == alvo {
            contagem += 1;
        }
    }

    (contagem, operacoes)
}

fn teste_ex2_contar_ocorrencias() {
    println!("\n EXERCÍCIO 2 — Contar ocorrências");

    let v = vec![1, 2, 3, 2, 2, 5, 2];
    let (qtd, ops) = contar_ocorrencias_i32(&v, 2);

    println!("Elemento 2 aparece {} vezes", qtd);
    println!("Operações realizadas: {}", ops);
}

// =====================================================
// EXERCÍCIO 3 — DADOS PARA GRÁFICO (CSV)
// =====================================================

fn gerar_dados_grafico_csv() {
    println!("\n EXERCÍCIO 3 — Dados para gráfico (copie e cole na planilha)");
    println!("tamanho,ops_simples,ops_interrompida_inicio,ops_interrompida_meio,ops_interrompida_final,ops_interrompida_inexistente");

    let tamanhos = [1_000_usize, 10_000, 100_000, 1_000_000];

    for &n in &tamanhos {
        let vetor = gerar_vetor(n);

        let (_r, ops_simples) = busca_sequencial_simples(&vetor, 1);

        let (_r, ops_ini) = busca_sequencial_interrompida(&vetor, 1);
        let (_r, ops_meio) = busca_sequencial_interrompida(&vetor, (n / 2) as i32);
        let (_r, ops_fim) = busca_sequencial_interrompida(&vetor, n as i32);
        let (_r, ops_inex) = busca_sequencial_interrompida(&vetor, -1);

        println!("{},{},{},{},{},{}", n, ops_simples, ops_ini, ops_meio, ops_fim, ops_inex);
    }

    println!("(No Excel/Sheets: colar -> selecionar colunas -> Inserir gráfico de linhas)");
}

// =====================================================
// EXERCÍCIO 4 — RETORNAR TODAS AS POSIÇÕES
// =====================================================

fn buscar_todas_posicoes_i32(vetor: &[i32], alvo: i32) -> (Vec<usize>, usize) {
    let mut operacoes = 0;
    let mut posicoes = Vec::new();

    for i in 0..vetor.len() {
        operacoes += 1;
        if vetor[i] == alvo {
            posicoes.push(i);
        }
    }

    (posicoes, operacoes)
}

fn teste_ex4_todas_posicoes() {
    println!("\n EXERCÍCIO 4 — Todas as posições");

    let v = vec![7, 1, 7, 3, 7, 7];
    let (pos, ops) = buscar_todas_posicoes_i32(&v, 7);

    println!("Posições do elemento 7: {:?}", pos);
    println!("Operações realizadas: {}", ops);
}

// =====================================================
// MAIN 
// =====================================================

fn main() {
    println!("\n🔬 EXPERIMENTO: COMPARAÇÃO DE ALGORITMOS DE BUSCA\n");

    // Cenário 1: Elemento no início do vetor
    println!("\n🎯 CENÁRIO 1: Elemento no início (melhor caso para interrupção)");
    executar_experimento(1_000, 5);
    executar_experimento(100_000, 5);
    executar_experimento(1_000_000, 5);

    // Cenário 2: Elemento no meio do vetor
    println!("\n\n🎯 CENÁRIO 2: Elemento no meio do vetor");
    executar_experimento(1_000, 500);
    executar_experimento(100_000, 50_000);
    executar_experimento(1_000_000, 500_000);

    // Cenário 3: Elemento no final do vetor (pior caso)
    println!("\n\n🎯 CENÁRIO 3: Elemento no final (pior caso)");
    executar_experimento(1_000, 1_000);
    executar_experimento(100_000, 100_000);
    executar_experimento(1_000_000, 1_000_000);

    // Cenário 4: Elemento não existe
    println!("\n\n🎯 CENÁRIO 4: Elemento não existe no vetor");
    executar_experimento(1_000, -1);
    executar_experimento(100_000, -1);
    executar_experimento(1_000_000, -1);

    // Passo 7.1: buscas múltiplas
    experimento_buscas_multiplas(10_000, 1_000);

    // Exercícios
    teste_ex1_busca_strings();
    teste_ex2_contar_ocorrencias();
    gerar_dados_grafico_csv();
    teste_ex4_todas_posicoes();

    println!("\n✅ Experimento concluído!\n");
}