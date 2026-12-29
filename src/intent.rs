//! Opt-in bilingual hints. Never execute the requested action or infer approval.
const HINTS: &[(&str, &str)] = &[
    ("/pitch","game idea|brainstorm|idea de juego|idea para un juego|crear un juego"),
    ("/plan","roadmap|milestones|choose an engine|hoja de ruta|hitos|motor elegir"),
    ("/art","art direction|looks flat|looks plastic|dirección artística|se ve plano|parece de plástico"),
    ("/arch","architecture|state machine|arquitectura|máquina de estados"),
    ("/juice","game feel|hit feedback|hit stop|impacto de los golpes|sensación de los golpes"),
    ("/narrative","dialogue|story arc|diálogos|arco narrativo"),
    ("/ui","hud|menu layout|menús|interfaz"),
    ("/qa","regression tests|test plan|pruebas de regresión|plan de pruebas"),
    ("/security","security review|secret leaks|revisión de seguridad|filtración de secretos"),
    ("/start","initialize gda|set up gda|inicializa gda|configura gda"),
    ("/resume","where we left off|resume work|donde quedamos|retoma el trabajo"),
    ("/doctor","existing project|diagnose my project|proyecto existente|diagnostica mi proyecto"),
    ("/review","code review|review my code|revisión de código|revisa mi código"),
    ("/prototype","prototype|greybox|prototipo|caja gris"),
    ("/level","level design|design a level|diseño de niveles|diseña un nivel"),
    ("/balance","difficulty curve|balance the economy|curva de dificultad|equilibra la economía"),
    ("/optimize","fps|stuttering|frame pacing|tirones|rendimiento"),
    ("/debug","crashes|through walls|debug|se cierra|atraviesa las paredes|depura"),
    ("/playtest","playtest|player feedback|prueba con jugadores|opiniones de jugadores"),
    ("/refactor","refactor|split this script|refactoriza|divide este script"),
    ("/save","save game|save system|save files|partida guardada|sistema de guardado"),
    ("/export","export|build for android|exportar|exporta|compilar para android"),
    ("/release","release checklist|publish on steam|launch checklist|publicar en steam|lista de lanzamiento"),
    ("/review-loop","review loop|independent reviews|ciclo de revisión|revisiones independientes"),
    ("/drift","design drift|compare docs|desvíos de diseño|compara la documentación"),
    ("/resolve","resolve findings|triage findings|resolver hallazgos|prioriza los hallazgos"),
    ("/audit","audit the build|build audit|audita la compilación|auditoría de la build"),
    ("/bootstrap","document this game|bootstrap docs|documenta este juego|genera la documentación"),
    ("/lite","tiny fix|small patch|arreglo mínimo|parche pequeño"),
];

pub fn suggest(text: &str) -> Result<&'static str, String> {
    let error = || "No unambiguous suggestion. Choose an explicit /phase".to_string();
    if text.len() > 4096 {
        return Err(error());
    }
    let lower = text.to_lowercase();
    let words: Vec<_> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect();
    if words.iter().any(|s| {
        matches!(
            *s,
            "no" | "never"
                | "not"
                | "don"
                | "dont"
                | "without"
                | "nunca"
                | "sin"
                | "evita"
                | "avoid"
        )
    }) {
        return Err(error());
    }
    let mut matches = HINTS.iter().filter(|(_, patterns)| {
        patterns.split('|').any(|pattern| {
            words
                .windows(pattern.split_whitespace().count())
                .any(|window| window.iter().copied().eq(pattern.split_whitespace()))
        })
    });
    let (route, _) = matches.next().ok_or_else(error)?;
    if matches.next().is_some() {
        return Err(error());
    }
    Ok(route)
}

#[test]
fn bilingual_corpus() {
    let rows = include_str!("../tests/evaluations/intents.tsv");
    assert_eq!(rows.lines().count(), 60);
    for row in rows.lines() {
        let mut fields = row.split('\t');
        let expected = fields.next().unwrap();
        for prompt in fields {
            assert_eq!(suggest(prompt).unwrap_or("-"), expected, "{prompt}");
        }
    }
}
