//! Nombres y descripciones en español de las opciones de configuración.

use crate::i18n::{Tr, t};
use crate::config::{
    AxisScale, BootstrapKind, CovarianceMode, FitMethod, LatexEngine, Notation, TickDirection, UncertaintyMethod,
};

pub const FIT_METHODS: [(FitMethod, Tr); 7] = [
    (FitMethod::Auto, Tr("Automático", "Automatic")),
    (FitMethod::Linear, Tr("Mínimos cuadrados lineales", "Linear least squares")),
    (FitMethod::LevenbergMarquardt, Tr("Levenberg–Marquardt", "Levenberg–Marquardt")),
    (FitMethod::GaussNewton, Tr("Gauss–Newton", "Gauss–Newton")),
    (FitMethod::NelderMead, Tr("Nelder–Mead + LM", "Nelder–Mead + LM")),
    (FitMethod::EffectiveVariance, Tr("Varianza efectiva", "Effective variance")),
    (FitMethod::Odr, Tr("ODR (distancia ortogonal)", "ODR (orthogonal distance)")),
];

pub fn fit_method_help(m: FitMethod) -> &'static str {
    match m {
        FitMethod::Auto => t("Varianza efectiva si hay errores en x; lineal si el modelo es lineal en los parámetros; si no, Levenberg–Marquardt.", "Effective variance if there are x errors; linear if the model is linear in its parameters; otherwise, Levenberg–Marquardt."),
        FitMethod::Linear => t("Solución exacta por SVD. Solo para modelos lineales en los parámetros (rectas, polinomios…).", "Exact solution by SVD. Only for models linear in their parameters (lines, polynomials…)."),
        FitMethod::LevenbergMarquardt => t("El estándar para modelos no lineales (como scipy.curve_fit o MINPACK).", "The standard for nonlinear models (like scipy.curve_fit or MINPACK)."),
        FitMethod::GaussNewton => t("Rápido con buenos valores iniciales y problemas bien condicionados.", "Fast with good initial values and well-conditioned problems."),
        FitMethod::NelderMead => t("Sin derivadas: útil si los valores iniciales están lejos. Se refina con LM al final.", "Derivative-free: useful if the initial values are far off. Refined with LM at the end."),
        FitMethod::EffectiveVariance => t("Considera errores en x: σ²ef = σy² + (f′·σx)². Habitual en laboratorios de física.", "Takes x errors into account: σ²eff = σy² + (f′·σx)². Common in physics laboratories."),
        FitMethod::Odr => t("Tratamiento riguroso de errores en x e y (ODRPACK, scipy.odr).", "Rigorous treatment of errors in x and y (ODRPACK, scipy.odr)."),
    }
}

pub const UNCERTAINTY_METHODS: [(UncertaintyMethod, Tr); 5] = [
    (UncertaintyMethod::Covariance, Tr("Matriz de covarianza", "Covariance matrix")),
    (UncertaintyMethod::Bootstrap, Tr("Bootstrap", "Bootstrap")),
    (UncertaintyMethod::MonteCarlo, Tr("Monte Carlo", "Monte Carlo")),
    (UncertaintyMethod::Jackknife, Tr("Jackknife", "Jackknife")),
    (UncertaintyMethod::ChiSquareProfile, Tr("Perfil de χ² (asimétrico)", "χ² profile (asymmetric)")),
];

pub fn uncertainty_help(m: UncertaintyMethod) -> &'static str {
    match m {
        UncertaintyMethod::Covariance => t("(JᵀWJ)⁻¹ en el óptimo. Rápido y estándar.", "(JᵀWJ)⁻¹ at the optimum. Fast and standard."),
        UncertaintyMethod::Bootstrap => t("Re-muestrea los datos y ajusta muchas veces. No supone errores normales.", "Resamples the data and fits many times. Does not assume normal errors."),
        UncertaintyMethod::MonteCarlo => t("Suma ruido con σx, σy a las mediciones y re-ajusta (GUM, Suplemento 1). Necesita errores.", "Adds noise with σx, σy to the measurements and refits (GUM, Supplement 1). Needs errors."),
        UncertaintyMethod::Jackknife => t("Deja fuera un punto cada vez: muestra cuánto pesa cada medición.", "Leaves out one point at a time: shows how much each measurement weighs."),
        UncertaintyMethod::ChiSquareProfile => t("Busca dónde χ² sube Δχ²: errores −/+ distintos en modelos muy no lineales.", "Finds where χ² rises by Δχ²: different −/+ errors in highly nonlinear models."),
    }
}

pub const COVARIANCE_MODES: [(CovarianceMode, Tr); 2] = [
    (CovarianceMode::ScaledByReducedChi2, Tr("Escalada por χ²_red (σ desconocidas)", "Scaled by χ²_red (unknown σ)")),
    (CovarianceMode::Absolute, Tr("Absoluta (σ conocidas)", "Absolute (known σ)")),
];

pub const BOOTSTRAP_KINDS: [(BootstrapKind, Tr); 2] = [
    (BootstrapKind::Residuals, Tr("Residuos", "Residuals")),
    (BootstrapKind::Pairs, Tr("Pares (x, y)", "Pairs (x, y)")),
];

pub const SCALES: [(AxisScale, Tr); 2] = [(AxisScale::Linear, Tr("Lineal", "Linear")), (AxisScale::Log10, Tr("Logarítmica", "Logarithmic"))];

pub const NOTATIONS: [(Notation, Tr); 3] = [
    (Notation::Auto, Tr("Automática", "Automatic")),
    (Notation::Fixed, Tr("Decimal (0,95)", "Decimal (0.95)")),
    (Notation::Scientific, Tr("Científica (9,5·10⁻¹)", "Scientific (9.5·10⁻¹)")),
];

pub const TICK_DIRECTIONS: [(TickDirection, Tr); 3] = [
    (TickDirection::In, Tr("Hacia dentro", "Inward")),
    (TickDirection::Out, Tr("Hacia fuera", "Outward")),
    (TickDirection::Both, Tr("A ambos lados", "Both sides")),
];

pub const ENGINES: [(LatexEngine, Tr); 2] = [
    (LatexEngine::LuaLatex, Tr("LuaLaTeX (cualquier fuente)", "LuaLaTeX (any font)")),
    (LatexEngine::PdfLatex, Tr("pdfLaTeX", "pdfLaTeX")),
];

pub const PROPAGATION_METHODS: [(crate::config::PropagationMethod, Tr); 5] = [
    (crate::config::PropagationMethod::Linear, Tr("Lineal (derivadas parciales, GUM)", "Linear (partial derivatives, GUM)")),
    (crate::config::PropagationMethod::SecondOrder, Tr("Segundo orden (GUM §5.1.2)", "Second order (GUM §5.1.2)")),
    (crate::config::PropagationMethod::MonteCarlo, Tr("Monte Carlo (GUM Suplemento 1)", "Monte Carlo (GUM Supplement 1)")),
    (crate::config::PropagationMethod::Kragten, Tr("Kragten (diferencias finitas)", "Kragten (finite differences)")),
    (crate::config::PropagationMethod::MaxBound, Tr("Cota máxima (Σ|∂f/∂x|·σ)", "Maximum bound (Σ|∂f/∂x|·σ)")),
];

pub fn propagation_help(m: crate::config::PropagationMethod) -> &'static str {
    use crate::config::PropagationMethod as P;
    match m {
        P::Linear => t("σ_f = √(Σ (∂f/∂xᵢ)² σᵢ²) + covarianzas. El método estándar; exacto si f es lineal en el rango de los errores.", "σ_f = √(Σ (∂f/∂xᵢ)² σᵢ²) + covariances. The standard method; exact if f is linear over the range of the errors."),
        P::SecondOrder => t("Añade términos con derivadas segundas y terceras y corrige el valor esperado. Úsalo si f es muy curva o los errores relativos son grandes.", "Adds terms with second and third derivatives and corrects the expected value. Use it if f is strongly curved or the relative errors are large."),
        P::MonteCarlo => t("Simula muchas mediciones posibles y mira cómo se distribuye f. No supone linealidad; da intervalos asimétricos si corresponde.", "Simulates many possible measurements and looks at how f is distributed. Does not assume linearity; gives asymmetric intervals when appropriate."),
        P::Kragten => t("Mueve cada variable ±σ y mide el cambio de f. Equivale al lineal sin derivar; es el método de las guías EURACHEM.", "Shifts each variable by ±σ and measures the change in f. Equivalent to the linear method without derivatives; it is the method of the EURACHEM guides."),
        P::MaxBound => t("Suma de los errores en valor absoluto: una cota del peor caso, más grande que σ. Habitual en cursos introductorios; no es una incertidumbre estándar.", "Sum of the errors in absolute value: a worst-case bound, larger than σ. Common in introductory courses; it is not a standard uncertainty."),
    }
}

pub const DISTRIBUTIONS: [(crate::config::InputDistribution, Tr); 3] = [
    (crate::config::InputDistribution::Normal, Tr("Normal", "Normal")),
    (crate::config::InputDistribution::Uniform, Tr("Uniforme", "Uniform")),
    (crate::config::InputDistribution::Triangular, Tr("Triangular", "Triangular")),
];
