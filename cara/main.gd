extends Control

var _hoy: VBoxContainer
var _archivo: VBoxContainer
var _perfil: VBoxContainer
var _vida: VBoxContainer
var _vida_lista: RichTextLabel
var _entidad_tipo: LineEdit
var _entidad_nombre: LineEdit
var _recuerdo: LineEdit
var _mision_nivel: LineEdit
var _mision_titulo: LineEdit
var _liga: VBoxContainer
var _liga_lista: RichTextLabel
var _liga_clase: LineEdit
var _liga_texto: LineEdit
var _mcp: ScrollContainer
var _mcp_caja: VBoxContainer
var _mcp_crea: RichTextLabel
var _mcp_ensenar: RichTextLabel
var _mcp_agentes: RichTextLabel
var _mcp_ajenos: RichTextLabel
var _mcp_nombre: LineEdit
var _mcp_destino: LineEdit
var _mcp_herramienta: LineEdit
var _mcp_args: LineEdit
var _mcp_bandeja: LineEdit
var _titulo: Label
var _dia: Label
var _nota: LineEdit
var _estado: Label
var _historial: RichTextLabel
var _fila_decir: HBoxContainer
var _texto: LineEdit
var _lista: RichTextLabel
var _busqueda: LineEdit
var _dialogo: FileDialog
var _nombre_cuenta: Label
var _trato: LineEdit
var _nan_estado: Label
var _nan_clave: LineEdit
var _import_pid := -1
var _import_espera := 0.0
var _avance := "/tmp/deprocast-importar-avance.json"
var _organos: VBoxContainer
var _organos_titulo: Label
var _organos_lista: RichTextLabel
var _organo := ""
var _organo_campos: Array[LineEdit] = []
var _organo_boton: Button
var _organo_pie: VBoxContainer
var _organo_gesto: LineEdit
var _organo_lista: LineEdit
var _organo_nota: LineEdit
var _organo_entidad: LineEdit
var _organo_proyecto: LineEdit
var _aire: VBoxContainer
var _aire_lista: RichTextLabel
var _aire_orden: LineEdit
var _espectro: Espectro
var _margen: MarginContainer
var _organo_fila: HBoxContainer
var _mapa_scroll: ScrollContainer
var _mapa_caja: VBoxContainer
var _mapa_carta: RichTextLabel
var _mapa_buscar: LineEdit
var _mapa_lienzo: Lienzo
var _mapa_lugares: VBoxContainer
var _mapa_otros: HFlowContainer
var _mapa_puntos: Array = []
var _mapa_gen := 0
var _mapa_hilos: Array = []
var _tv_estado: Label
var _tv_enlace: LineEdit
var _tv_opciones: VBoxContainer
var _tv_marca: Label
var _tv_menu: PanelContainer
var _tv_menu_caja: VBoxContainer
var _tv_dialogo: FileDialog
var _tv_video := ""
var _mesa_raiz: Control
var _cajon: Control
var _cajon_panel: Panel
var _modal_titulo: Label
var _modal_cuerpo: Control
var _banda: HBoxContainer
var _minimizados: Array = []
var _modal_abierto := ""
var _cajon_cambio: HBoxContainer
var _trato_lbl: Label
var _fecha_lbl: Label
var _todo_el_dia: Label
var _franja_barra: Control
var _capa_bloques: Control
var _marca: ColorRect
var _marca_hora: Label
var _carta_caja: VBoxContainer
var _mano: HBoxContainer
var _papel_pozo: Control
var _papeles_caja: HBoxContainer
var _liga_pozo: Control
var _fichas_caja: VBoxContainer
var _lapidas_caja: VBoxContainer
var _voz: Label
var _modo_lbl: Label
var _linea: LineEdit
var _placas: Array = []
var _mesa: Dictionary = {}
var _modo := "hablar"
var _papeles := {}
var _fichas_nodo := {}
var _animando := false
var _menu: Control
var _menu_caja: VBoxContainer
var _menu_estado: Dictionary = {}
var _menu_donde := ""
var _pintando_menu := false
var _vinculo_de := ""
var _dialogo_vincular: FileDialog
var _chat: Control
var _chat_historial: RichTextLabel
var _chat_linea: LineEdit
var _chat_estado: Label
var _micro: Label
var _grabando := false
var _grab_pid := -1
const _WAV := "/tmp/deprocast-micro.wav"
var _nucleo_bin := ""
var _nucleo_cache := {}
var _nucleo_mutex := Mutex.new()
var _pedido_gen := {}
var _carga_hilos: Array = []
var _espacio_abierto := false
var _mesa_cargada := false
const _CACHE_MS := 3000
const _TITULO_VENTANA := "Deprocast"

const DOMINIOS := ["Captura", "Criba", "Biblioteca", "Memoria", "Territorio", "Finanzas", "Derecho", "Vitalidad"]
const ORGANOS := {
	"Captura": ["corpus", "taller"],
	"Criba": ["criba", "fragua", "revision"],
	"Biblioteca": ["archivo", "academia"],
	"Memoria": ["vida", "suenos"],
	"Territorio": ["calendario", "mapa", "aire"],
	"Finanzas": ["plata"],
	"Derecho": ["cuentas"],
	"Vitalidad": ["salud"],
}
const _ARBOL := {
	"dia": [
		["Mesa", "mesa"], ["Calendario", "calendario"], ["Línea", "linea"],
		["Tu día", "tudia"], ["Aire", "aire"], ["Tele", "tv"],
	],
	"vida": [
		["Vida", "vida"], ["Misiones", "misiones"], ["Salud", "salud"],
		["Sueños", "suenos"], ["Cápsulas", "capsulas"], ["Personas", "personas"],
	],
	"liga": [
		["Liga", "liga"], ["Fragua", "fragua"], ["Criba", "criba"],
		["Criba 72", "criba72"], ["Mano", "mano"], ["Para validar", "revision"],
	],
	"saber": [
		["Archivo", "archivo"], ["Corpus", "corpus"], ["Cuadernos", "cuadernos"],
		["Academia", "academia"], ["Idiomas", "idiomas"], ["Librería", "libreria"],
		["Prensa", "prensa"], ["Feed", "feed"], ["Radar", "radar"], ["Observatorio", "observatorio"],
	],
	"mundo": [
		["Mapa", "mapa"], ["Mapamundi", "mapamundi"], ["Taller", "taller"],
		["Grafo", "grafo"], ["Explorar", "discovery"],
	],
	"casa": [
		["Plata", "plata"], ["Redes", "cuentas"], ["Campañas", "campanas"],
		["Chiwt", "chiwt"], ["Perfil", "perfil"], ["MCP", "mcp"],
	],
}
const _TITULO := {
	"linea": "Línea", "tudia": "Tu día", "misiones": "Misiones", "capsulas": "Cápsulas",
	"personas": "Personas", "criba72": "Criba 72", "mano": "Mano", "cuadernos": "Cuadernos",
	"idiomas": "Idiomas", "libreria": "Librería", "prensa": "Prensa", "feed": "Feed",
	"radar": "Radar", "observatorio": "Observatorio", "mapamundi": "Mapamundi",
	"grafo": "Grafo", "discovery": "Explorar", "campanas": "Campañas", "chiwt": "Chiwt",
}
const _SIGLA := {
	"GEN": "generativo",
	"EJE": "ejecutivo",
	"GER": "gerente",
	"BUS": "buscador",
	"CRA": "crawler",
	"VEC": "vectorizador",
	"CLA": "clasificador",
	"EXT": "extractor",
	"AUD": "auditor",
}

func _ready() -> void:
	_fijar_titulo()
	_armar()
	_cerrar_cajon()
	_abrir()
	get_window().files_dropped.connect(_soltar_en_menu)
	call_deferred("_fijar_titulo")
	var frase := OS.get_environment("DEPROCAST_FRASE")
	if frase != "":
		_decir(frase)
	if frase != "" or OS.get_environment("DEPROCAST_VOLCAR") == "1":
		var salida := FileAccess.open("/tmp/deprocast-cara-historial.json", FileAccess.WRITE)
		if salida:
			salida.store_string(JSON.stringify(_nucleo(["historial"])))
			salida.close()
		get_tree().quit()

func _fijar_titulo() -> void:
	var ventana := get_window()
	if ventana:
		ventana.title = _TITULO_VENTANA
	# Godot 4.7: window_set_title(title, window_id=0)
	DisplayServer.window_set_title(_TITULO_VENTANA, DisplayServer.MAIN_WINDOW_ID)

func _armar() -> void:
	var fondo := ColorRect.new()
	fondo.color = Color("0f1012")
	fondo.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(fondo)
	_armar_mesa()
	_armar_menu()
	_armar_chat()
	_armar_cajon()
	_mesa_raiz.visible = false

	_margen = MarginContainer.new()
	_margen.set_anchors_preset(Control.PRESET_FULL_RECT)
	for lado in ["margin_left", "margin_right", "margin_top", "margin_bottom"]:
		_margen.add_theme_constant_override(lado, 24)
	_modal_cuerpo.add_child(_margen)

	var columna := VBoxContainer.new()
	columna.add_theme_constant_override("separation", 10)
	_margen.add_child(columna)

	_cajon_cambio = HBoxContainer.new()
	_cajon_cambio.add_theme_constant_override("separation", 16)
	columna.add_child(_cajon_cambio)

	_estado = Label.new()
	_estado.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	columna.add_child(_estado)

	_hoy = _panel()
	_archivo = _panel()
	_perfil = _panel()
	_vida = _panel()
	_liga = _panel()
	_mcp = ScrollContainer.new()
	_mcp.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_mcp.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_mcp.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_mcp_caja = VBoxContainer.new()
	_mcp_caja.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_mcp_caja.add_theme_constant_override("separation", 8)
	_mcp.add_child(_mcp_caja)
	_mcp.resized.connect(func(): _mcp_caja.custom_minimum_size = Vector2(_mcp.size.x, 0))
	columna.add_child(_hoy)
	columna.add_child(_archivo)
	columna.add_child(_vida)
	columna.add_child(_liga)
	columna.add_child(_mcp)
	columna.add_child(_perfil)
	_aire = _armar_aire()
	columna.add_child(_aire)

	_organos = _panel()
	columna.add_child(_organos)
	_organos_titulo = Label.new()
	_organos_titulo.add_theme_font_size_override("font_size", 22)
	_organos.add_child(_organos_titulo)
	_organos_lista = RichTextLabel.new()
	_organos_lista.bbcode_enabled = true
	_organos_lista.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_organos_lista.add_theme_color_override("default_color", Color("e6e6e8"))
	_organos.add_child(_organos_lista)
	_organo_fila = HBoxContainer.new()
	_organo_fila.add_theme_constant_override("separation", 8)
	_organos.add_child(_organo_fila)
	for _i in 4:
		var campo := LineEdit.new()
		campo.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		campo.text_submitted.connect(func(_t): _crear_organo())
		_organo_fila.add_child(campo)
		_organo_campos.append(campo)
	_organo_boton = Button.new()
	_organo_boton.text = "Crear"
	_organo_boton.custom_minimum_size = Vector2(0, 44)
	_organo_boton.pressed.connect(_crear_organo)
	_organo_fila.add_child(_organo_boton)
	_armar_mapa()
	_organo_pie = VBoxContainer.new()
	_organo_pie.add_theme_constant_override("separation", 8)
	_organos.add_child(_organo_pie)
	var fila_gesto := HBoxContainer.new()
	fila_gesto.add_theme_constant_override("separation", 8)
	_organo_pie.add_child(fila_gesto)
	_organo_gesto = LineEdit.new()
	_organo_gesto.placeholder_text = "like, retuit, guardar, compartir, comentar, seguir, lista"
	_organo_gesto.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	fila_gesto.add_child(_organo_gesto)
	_organo_lista = LineEdit.new()
	_organo_lista.placeholder_text = "Lista"
	_organo_lista.custom_minimum_size = Vector2(140, 0)
	fila_gesto.add_child(_organo_lista)
	var fila_nota_pie := HBoxContainer.new()
	fila_nota_pie.add_theme_constant_override("separation", 8)
	_organo_pie.add_child(fila_nota_pie)
	_organo_nota = LineEdit.new()
	_organo_nota.placeholder_text = "Nota al pie"
	_organo_nota.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	fila_nota_pie.add_child(_organo_nota)
	_organo_entidad = LineEdit.new()
	_organo_entidad.placeholder_text = "Entidad"
	_organo_entidad.custom_minimum_size = Vector2(110, 0)
	fila_nota_pie.add_child(_organo_entidad)
	_organo_proyecto = LineEdit.new()
	_organo_proyecto.placeholder_text = "Proyecto"
	_organo_proyecto.custom_minimum_size = Vector2(120, 0)
	fila_nota_pie.add_child(_organo_proyecto)

	_titulo = Label.new()
	_titulo.add_theme_font_size_override("font_size", 22)
	_titulo.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_hoy.add_child(_titulo)
	_dia = Label.new()
	_dia.add_theme_color_override("font_color", Color("9a9ca4"))
	_hoy.add_child(_dia)

	var fila_nota := HBoxContainer.new()
	fila_nota.add_theme_constant_override("separation", 8)
	_hoy.add_child(fila_nota)
	_nota = LineEdit.new()
	_nota.placeholder_text = "Nota del día"
	_nota.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_nota.text_submitted.connect(func(_t): _guardar_nota())
	fila_nota.add_child(_nota)
	var guardar_nota := Button.new()
	guardar_nota.text = "Anotar"
	guardar_nota.pressed.connect(_guardar_nota)
	fila_nota.add_child(guardar_nota)

	var fila_tv := HBoxContainer.new()
	fila_tv.add_theme_constant_override("separation", 8)
	_hoy.add_child(fila_tv)
	var conectar_tv := Button.new()
	conectar_tv.text = "Conectar TV"
	conectar_tv.pressed.connect(_conectar_tv.bind(""))
	fila_tv.add_child(conectar_tv)
	_tv_estado = Label.new()
	_tv_estado.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_tv_estado.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_tv_estado.add_theme_color_override("font_color", Color("9a9ca4"))
	fila_tv.add_child(_tv_estado)
	_tv_opciones = VBoxContainer.new()
	_tv_opciones.add_theme_constant_override("separation", 8)
	_hoy.add_child(_tv_opciones)
	var fila_pasar := HBoxContainer.new()
	fila_pasar.add_theme_constant_override("separation", 8)
	_hoy.add_child(fila_pasar)
	_tv_enlace = LineEdit.new()
	_tv_enlace.placeholder_text = "Enlace o archivo para la TV"
	_tv_enlace.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_tv_enlace.text_submitted.connect(func(_t): _pasar_tv())
	fila_pasar.add_child(_tv_enlace)
	var pasar_tv := Button.new()
	pasar_tv.text = "Pasar"
	pasar_tv.pressed.connect(_pasar_tv)
	fila_pasar.add_child(pasar_tv)
	var parar_tv := Button.new()
	parar_tv.text = "Parar"
	parar_tv.pressed.connect(_parar_tv)
	fila_pasar.add_child(parar_tv)

	_historial = RichTextLabel.new()
	_historial.bbcode_enabled = true
	_historial.scroll_following = true
	_historial.scroll_active = false
	_historial.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_historial.add_theme_color_override("default_color", Color("e6e6e8"))
	_hoy.add_child(_historial)

	_fila_decir = HBoxContainer.new()
	_fila_decir.add_theme_constant_override("separation", 8)
	_hoy.add_child(_fila_decir)
	var fila := _fila_decir
	_texto = LineEdit.new()
	_texto.placeholder_text = "Escribí"
	_texto.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_texto.text_submitted.connect(func(_t): _al_enviar())
	fila.add_child(_texto)
	var enviar := Button.new()
	enviar.text = "Enviar"
	enviar.pressed.connect(_al_enviar)
	fila.add_child(enviar)

	var fila_buscar := HBoxContainer.new()
	fila_buscar.add_theme_constant_override("separation", 8)
	_archivo.add_child(fila_buscar)
	_busqueda = LineEdit.new()
	_busqueda.placeholder_text = "Buscar en el archivo"
	_busqueda.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_busqueda.text_submitted.connect(func(_t): _buscar_archivo())
	fila_buscar.add_child(_busqueda)
	var buscar := Button.new()
	buscar.text = "Buscar"
	buscar.pressed.connect(_buscar_archivo)
	fila_buscar.add_child(buscar)
	var guardar_pieza := Button.new()
	guardar_pieza.text = "Guardar nota"
	guardar_pieza.pressed.connect(_al_archivo)
	fila_buscar.add_child(guardar_pieza)
	var abrir_archivo := Button.new()
	abrir_archivo.text = "Abrir archivo"
	abrir_archivo.pressed.connect(_elegir_archivo)
	fila_buscar.add_child(abrir_archivo)
	_dialogo = FileDialog.new()
	_dialogo.file_mode = FileDialog.FILE_MODE_OPEN_FILE
	_dialogo.access = FileDialog.ACCESS_FILESYSTEM
	_dialogo.filters = PackedStringArray(["*.txt,*.md,*.markdown ; Texto", "*.json ; Estado Deprocast"])
	_dialogo.title = "Abrir en el archivo"
	_dialogo.file_selected.connect(_archivo_elegido)
	add_child(_dialogo)

	_lista = RichTextLabel.new()
	_lista.bbcode_enabled = true
	_lista.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_lista.add_theme_color_override("default_color", Color("e6e6e8"))
	_archivo.add_child(_lista)

	var encabezado := Label.new()
	encabezado.text = "Perfil"
	encabezado.add_theme_font_size_override("font_size", 22)
	_perfil.add_child(encabezado)
	var aclaracion := Label.new()
	aclaracion.text = "El nombre de la cuenta no se cambia acá. El trato es cómo se dirige a usted."
	aclaracion.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	aclaracion.add_theme_color_override("font_color", Color("9a9ca4"))
	_perfil.add_child(aclaracion)
	_nombre_cuenta = Label.new()
	_nombre_cuenta.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_perfil.add_child(_nombre_cuenta)

	var fila_trato := HBoxContainer.new()
	fila_trato.add_theme_constant_override("separation", 8)
	_perfil.add_child(fila_trato)
	var etiqueta := Label.new()
	etiqueta.text = "Trato"
	fila_trato.add_child(etiqueta)
	_trato = LineEdit.new()
	_trato.placeholder_text = "Lautaro"
	_trato.custom_minimum_size = Vector2(180, 0)
	_trato.text_submitted.connect(func(_t): _guardar_trato())
	fila_trato.add_child(_trato)
	var guardar := Button.new()
	guardar.text = "Guardar"
	guardar.pressed.connect(_guardar_trato)
	fila_trato.add_child(guardar)

	var nan_titulo := Label.new()
	nan_titulo.text = "NaN"
	nan_titulo.add_theme_font_size_override("font_size", 18)
	_perfil.add_child(nan_titulo)
	_nan_estado = Label.new()
	_nan_estado.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_nan_estado.add_theme_color_override("font_color", Color("9a9ca4"))
	_perfil.add_child(_nan_estado)
	var fila_nan := HBoxContainer.new()
	fila_nan.add_theme_constant_override("separation", 8)
	_perfil.add_child(fila_nan)
	_nan_clave = LineEdit.new()
	_nan_clave.placeholder_text = "Clave de NaN"
	_nan_clave.secret = true
	_nan_clave.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	fila_nan.add_child(_nan_clave)
	var vincular := Button.new()
	vincular.text = "Vincular"
	vincular.pressed.connect(_vincular_nan)
	fila_nan.add_child(vincular)
	var olvidar := Button.new()
	olvidar.text = "Quitar"
	olvidar.pressed.connect(_olvidar_nan)
	fila_nan.add_child(olvidar)

	var vida_titulo := Label.new()
	vida_titulo.text = "Vida"
	vida_titulo.add_theme_font_size_override("font_size", 22)
	_vida.add_child(vida_titulo)
	_vida_lista = RichTextLabel.new()
	_vida_lista.bbcode_enabled = true
	_vida_lista.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_vida_lista.add_theme_color_override("default_color", Color("e6e6e8"))
	_vida.add_child(_vida_lista)
	var fila_entidad := HBoxContainer.new()
	fila_entidad.add_theme_constant_override("separation", 8)
	_vida.add_child(fila_entidad)
	_entidad_tipo = LineEdit.new()
	_entidad_tipo.placeholder_text = "persona"
	_entidad_tipo.custom_minimum_size = Vector2(120, 0)
	fila_entidad.add_child(_entidad_tipo)
	_entidad_nombre = LineEdit.new()
	_entidad_nombre.placeholder_text = "Nombre"
	_entidad_nombre.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	fila_entidad.add_child(_entidad_nombre)
	var alta := Button.new()
	alta.text = "Entidad"
	alta.pressed.connect(_alta_entidad)
	fila_entidad.add_child(alta)
	var fila_recuerdo := HBoxContainer.new()
	fila_recuerdo.add_theme_constant_override("separation", 8)
	_vida.add_child(fila_recuerdo)
	_recuerdo = LineEdit.new()
	_recuerdo.placeholder_text = "Un recuerdo"
	_recuerdo.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	fila_recuerdo.add_child(_recuerdo)
	var guardar_recuerdo := Button.new()
	guardar_recuerdo.text = "Recordar"
	guardar_recuerdo.pressed.connect(_guardar_recuerdo)
	fila_recuerdo.add_child(guardar_recuerdo)
	var fila_mision := HBoxContainer.new()
	fila_mision.add_theme_constant_override("separation", 8)
	_vida.add_child(fila_mision)
	_mision_nivel = LineEdit.new()
	_mision_nivel.placeholder_text = "primaria"
	_mision_nivel.custom_minimum_size = Vector2(120, 0)
	fila_mision.add_child(_mision_nivel)
	_mision_titulo = LineEdit.new()
	_mision_titulo.placeholder_text = "Misión"
	_mision_titulo.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	fila_mision.add_child(_mision_titulo)
	var fijar := Button.new()
	fijar.text = "Fijar"
	fijar.pressed.connect(_fijar_mision)
	fila_mision.add_child(fijar)

	var liga_titulo := Label.new()
	liga_titulo.text = "Liga"
	liga_titulo.add_theme_font_size_override("font_size", 22)
	_liga.add_child(liga_titulo)
	_liga_lista = RichTextLabel.new()
	_liga_lista.bbcode_enabled = true
	_liga_lista.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_liga_lista.add_theme_color_override("default_color", Color("e6e6e8"))
	_liga.add_child(_liga_lista)
	var fila_liga := HBoxContainer.new()
	fila_liga.add_theme_constant_override("separation", 8)
	_liga.add_child(fila_liga)
	_liga_clase = LineEdit.new()
	_liga_clase.placeholder_text = "buscador"
	_liga_clase.custom_minimum_size = Vector2(120, 0)
	fila_liga.add_child(_liga_clase)
	_liga_texto = LineEdit.new()
	_liga_texto.placeholder_text = "Encargo"
	_liga_texto.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	fila_liga.add_child(_liga_texto)
	var boton_forjar := Button.new()
	boton_forjar.text = "Forjar"
	boton_forjar.pressed.connect(_forjar)
	fila_liga.add_child(boton_forjar)
	var boton_publicar := Button.new()
	boton_publicar.text = "Publicar"
	boton_publicar.pressed.connect(_publicar)
	fila_liga.add_child(boton_publicar)
	var boton_tick := Button.new()
	boton_tick.text = "Tick"
	boton_tick.pressed.connect(_tick)
	fila_liga.add_child(boton_tick)

	_titulo_bloque(_mcp_caja, "Crea")
	var crea_nota := Label.new()
	crea_nota.text = "Deprocast es el servidor. Otro agente lo arranca y lee el archivo."
	crea_nota.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	crea_nota.add_theme_color_override("font_color", Color("9a9ca4"))
	_mcp_caja.add_child(crea_nota)
	_mcp_crea = _texto_largo(_mcp_caja)

	_titulo_bloque(_mcp_caja, "Enseña")
	_mcp_ensenar = _texto_largo(_mcp_caja)

	_titulo_bloque(_mcp_caja, "Manual agéntico")
	_mcp_agentes = _texto_largo(_mcp_caja)

	_titulo_bloque(_mcp_caja, "Usa")
	var usa_nota := Label.new()
	usa_nota.text = "Anotá un MCP ajeno, estudialo y sus herramientas entran al archivo. Una de solo lectura se puede llamar. Si escribe, queda en la bandeja."
	usa_nota.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	usa_nota.add_theme_color_override("font_color", Color("9a9ca4"))
	_mcp_caja.add_child(usa_nota)
	_mcp_ajenos = _texto_largo(_mcp_caja)

	var fila_anotar := HBoxContainer.new()
	fila_anotar.add_theme_constant_override("separation", 8)
	_mcp_caja.add_child(fila_anotar)
	_mcp_nombre = LineEdit.new()
	_mcp_nombre.placeholder_text = "Nombre"
	_mcp_nombre.custom_minimum_size = Vector2(140, 0)
	fila_anotar.add_child(_mcp_nombre)
	_mcp_destino = LineEdit.new()
	_mcp_destino.placeholder_text = "https://… o comando"
	_mcp_destino.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	fila_anotar.add_child(_mcp_destino)
	var anotar := Button.new()
	anotar.text = "Anotar"
	anotar.pressed.connect(_anotar_mcp)
	fila_anotar.add_child(anotar)
	var estudiar := Button.new()
	estudiar.text = "Estudiar"
	estudiar.pressed.connect(_estudiar_mcp)
	fila_anotar.add_child(estudiar)

	var fila_usar := HBoxContainer.new()
	fila_usar.add_theme_constant_override("separation", 8)
	_mcp_caja.add_child(fila_usar)
	_mcp_herramienta = LineEdit.new()
	_mcp_herramienta.placeholder_text = "Herramienta"
	_mcp_herramienta.custom_minimum_size = Vector2(140, 0)
	fila_usar.add_child(_mcp_herramienta)
	_mcp_args = LineEdit.new()
	_mcp_args.placeholder_text = "Argumentos JSON"
	_mcp_args.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	fila_usar.add_child(_mcp_args)
	var usar := Button.new()
	usar.text = "Usar"
	usar.pressed.connect(_usar_mcp)
	fila_usar.add_child(usar)

	var fila_bandeja := HBoxContainer.new()
	fila_bandeja.add_theme_constant_override("separation", 8)
	_mcp_caja.add_child(fila_bandeja)
	_mcp_bandeja = LineEdit.new()
	_mcp_bandeja.placeholder_text = "Número de bandeja"
	_mcp_bandeja.custom_minimum_size = Vector2(180, 0)
	fila_bandeja.add_child(_mcp_bandeja)
	var aceptar := Button.new()
	aceptar.text = "Aceptar"
	aceptar.pressed.connect(_aceptar_bandeja)
	fila_bandeja.add_child(aceptar)

func _cargar_vida() -> void:
	_vida_lista.clear()
	_vida_lista.append_text("[color=#9a9ca4]…[/color]")
	var gen := _siguiente_pedido("vida")
	var hilo := Thread.new()
	_carga_hilos.append(hilo)
	hilo.start(_vida_en_fondo.bind(gen, hilo))

func _vida_en_fondo(gen: int, hilo: Thread) -> void:
	var entidades := _nucleo(PackedStringArray(["entidades"]))
	var recuerdos := _nucleo(PackedStringArray(["memoria"]))
	var misiones := _nucleo(PackedStringArray(["misiones"]))
	call_deferred("_vida_lista_ready", gen, entidades, recuerdos, misiones, hilo)

func _vida_lista_ready(gen: int, entidades: Dictionary, recuerdos: Dictionary, misiones: Dictionary, hilo: Thread) -> void:
	if hilo != null and hilo.is_started():
		hilo.wait_to_finish()
	_carga_hilos.erase(hilo)
	if not _pedido_vigente("vida", gen) or _modal_abierto != "vida":
		return
	_vida_lista.clear()
	_vida_lista.append_text("[color=#c4a062][b]Entidades[/b][/color] [color=#9a9ca4]últimas[/color]\n")
	for e in entidades.get("entidades", []):
		_vida_lista.append_text("%s · %s\n" % [str(e.get("tipo", "")), str(e.get("nombre", ""))])
	_vida_lista.append_text("\n[color=#c4a062][b]Memoria[/b][/color] [color=#9a9ca4]últimas[/color]\n")
	for r in recuerdos.get("recuerdos", []):
		_vida_lista.append_text("%s · %s\n" % [str(r.get("tipo", "")), str(r.get("texto", ""))])
	_vida_lista.append_text("\n[color=#c4a062][b]Misiones[/b][/color] [color=#9a9ca4]abiertas[/color]\n")
	for m in misiones.get("misiones", []):
		_vida_lista.append_text("%s · %s\n" % [str(m.get("nivel", "")), str(m.get("titulo", ""))])

func _alta_entidad() -> void:
	var nombre := _entidad_nombre.text.strip_edges()
	if nombre == "":
		_aviso("La entidad necesita nombre.", true)
		return
	var tipo := _entidad_tipo.text.strip_edges()
	if tipo == "":
		tipo = "persona"
	var args: PackedStringArray = ["entidad", "--tipo", tipo, "--texto", nombre]
	var respuesta := _nucleo(args)
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo guardar la entidad.")), true)
		return
	_entidad_nombre.text = ""
	_aviso("Quedó %s." % str(respuesta.get("nombre", nombre)), false)
	_cargar_vida()

func _guardar_recuerdo() -> void:
	var texto := _recuerdo.text.strip_edges()
	if texto == "":
		return
	var respuesta := _nucleo(["recordar", "--texto", texto])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo guardar el recuerdo.")), true)
		return
	_recuerdo.text = ""
	_aviso("Quedó en la memoria.", false)
	_cargar_vida()

func _fijar_mision() -> void:
	var titulo := _mision_titulo.text.strip_edges()
	if titulo == "":
		return
	var nivel := _mision_nivel.text.strip_edges()
	if nivel == "":
		nivel = "primaria"
	var respuesta := _nucleo(["mision", "--nivel", nivel, "--texto", titulo])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo fijar la misión.")), true)
		return
	_mision_titulo.text = ""
	_aviso("Quedó la misión.", false)
	_cargar_vida()

func _cargar_liga() -> void:
	_liga_lista.clear()
	_liga_lista.append_text("[color=#9a9ca4]…[/color]")
	var gen := _siguiente_pedido("liga")
	var hilo := Thread.new()
	_carga_hilos.append(hilo)
	hilo.start(_liga_en_fondo.bind(gen, hilo))

func _liga_en_fondo(gen: int, hilo: Thread) -> void:
	var fichas := _nucleo(PackedStringArray(["roster"]))
	var tareas := _nucleo(PackedStringArray(["tareas"]))
	call_deferred("_liga_lista_ready", gen, fichas, tareas, hilo)

func _liga_lista_ready(gen: int, fichas: Dictionary, tareas: Dictionary, hilo: Thread) -> void:
	if hilo != null and hilo.is_started():
		hilo.wait_to_finish()
	_carga_hilos.erase(hilo)
	if not _pedido_vigente("liga", gen) or _modal_abierto != "liga":
		return
	_liga_lista.clear()
	_liga_lista.append_text("[color=#c4a062][b]Roster[/b][/color]\n")
	for f in fichas.get("fichas", []):
		_liga_lista.append_text("%s · %s · %s\n" % [str(f.get("id", "")), str(f.get("clase", "")), str(f.get("estado", ""))])
	_liga_lista.append_text("\n[color=#c4a062][b]Bus[/b][/color]\n")
	for t in tareas.get("tareas", []):
		_liga_lista.append_text("#%s · %s · %s\n" % [str(t.get("id", "")), str(t.get("clase", "")), str(t.get("estado", ""))])

func _forjar() -> void:
	var clase := _liga_clase.text.strip_edges()
	if clase == "":
		clase = "buscador"
	var respuesta := _nucleo(["forjar", "--clase", clase])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo forjar.")), true)
		return
	_aviso("Quedó %s." % str(respuesta.get("id", "")), false)
	_cargar_liga()

func _publicar() -> void:
	var clase := _liga_clase.text.strip_edges()
	if clase == "":
		clase = "buscador"
	var texto := _liga_texto.text.strip_edges()
	var respuesta := _nucleo(["publicar", "--clase", clase, "--texto", texto])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo publicar.")), true)
		return
	_liga_texto.text = ""
	_aviso("Quedó en el bus.", false)
	_cargar_liga()

func _tick() -> void:
	var respuesta := _nucleo(["tick"])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "El tick no corrió.")), true)
		return
	var eventos: Array = respuesta.get("eventos", [])
	if eventos.is_empty():
		_aviso("Tick sin novedades.", false)
	else:
		_aviso(str(eventos[0].get("texto", "Tick.")), false)
	_cargar_liga()

func _titulo_bloque(padre: Node, texto: String) -> void:
	var label := Label.new()
	label.text = texto
	label.add_theme_font_size_override("font_size", 18)
	label.add_theme_color_override("font_color", Color("c4a062"))
	padre.add_child(label)

func _texto_largo(padre: Node) -> RichTextLabel:
	var label := RichTextLabel.new()
	label.bbcode_enabled = false
	label.fit_content = true
	label.scroll_active = false
	label.selection_enabled = true
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	label.add_theme_color_override("default_color", Color("e6e6e8"))
	padre.add_child(label)
	return label

func _cargar_mcp() -> void:
	_mcp_crea.text = "…"
	_mcp_ensenar.text = "…"
	_mcp_agentes.text = "…"
	_mcp_ajenos.text = "…"
	var gen := _siguiente_pedido("mcp")
	var hilo := Thread.new()
	_carga_hilos.append(hilo)
	hilo.start(_mcp_en_fondo.bind(gen, hilo))

func _mcp_en_fondo(gen: int, hilo: Thread) -> void:
	var ficha := _nucleo(PackedStringArray(["mcp-ficha"]))
	var lista := _nucleo(PackedStringArray(["mcp-ajenos"]))
	call_deferred("_mcp_listo", gen, ficha, lista, hilo)

func _mcp_listo(gen: int, ficha: Dictionary, lista: Dictionary, hilo: Thread) -> void:
	if hilo != null and hilo.is_started():
		hilo.wait_to_finish()
	_carga_hilos.erase(hilo)
	if not _pedido_vigente("mcp", gen) or _modal_abierto != "mcp":
		return
	if not bool(ficha.get("ok", false)):
		_aviso(str(ficha.get("error", "No pude leer la ficha MCP.")), true)
		return
	var crea := str(ficha.get("instrucciones", "")) + "\n\nHerramientas\n"
	for h in ficha.get("herramientas", []):
		crea += "- %s. %s\n" % [str(h.get("name", "")), str(h.get("description", ""))]
	crea += "\nPara pegar en el cliente\n\n"
	crea += str(ficha.get("config_texto", ""))
	_mcp_crea.text = crea
	_mcp_ensenar.text = str(ficha.get("ensenar", ""))
	_mcp_agentes.text = str(ficha.get("agentes", ""))
	_pintar_ajenos(lista)

func _cargar_ajenos() -> void:
	_pedir_nucleo(PackedStringArray(["mcp-ajenos"]), "_ajenos_listos", {})

func _ajenos_listos(lista: Dictionary, _meta: Dictionary) -> void:
	if _modal_abierto != "mcp":
		return
	_pintar_ajenos(lista)

func _pintar_ajenos(lista: Dictionary) -> void:
	if not bool(lista.get("ok", false)):
		_mcp_ajenos.text = str(lista.get("error", "No pude listar los MCP ajenos."))
		return
	var ajenos: Array = lista.get("ajenos", [])
	if ajenos.is_empty():
		_mcp_ajenos.text = "Todavía no hay MCP ajenos. Anotá una URL o un comando. Estudiarlo mete las herramientas en el archivo, sin la dirección ni el comando."
		return
	var texto := ""
	for a in ajenos:
		var estado := "estudiado" if bool(a.get("estudiado", false)) else "sin estudiar"
		texto += "%s · %s · %s\n  %s\n" % [str(a.get("nombre", "")), str(a.get("transporte", "")), estado, str(a.get("destino", ""))]
		if a.get("pieza") != null:
			texto += "  pieza #%s\n" % str(a.get("pieza"))
		for h in a.get("herramientas", []):
			var modo := "solo lectura" if bool(h.get("lectura", false)) else "pide un sí"
			texto += "  - %s · %s. %s\n" % [str(h.get("name", "")), modo, str(h.get("description", ""))]
		texto += "\n"
	_mcp_ajenos.text = texto

func _anotar_mcp() -> void:
	var nombre := _mcp_nombre.text.strip_edges()
	var destino := _mcp_destino.text.strip_edges()
	if nombre == "" or destino == "":
		_aviso("El MCP ajeno necesita nombre y URL o comando.", true)
		return
	var bandera := "--url" if destino.begins_with("http://") or destino.begins_with("https://") else "--comando"
	var respuesta := _nucleo(["mcp-anotar", "--texto", nombre, bandera, destino])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo anotar.")), true)
		return
	_aviso("Quedó anotado %s." % nombre, false)
	_cargar_ajenos()

func _estudiar_mcp() -> void:
	var nombre := _mcp_nombre.text.strip_edges()
	if nombre == "":
		_aviso("Decí el nombre del MCP a estudiar.", true)
		return
	var respuesta := _nucleo(["mcp-estudiar", "--texto", nombre])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo estudiar.")), true)
		return
	_aviso("Estudiado. Entró al archivo como pieza #%s." % str(respuesta.get("pieza", "")), false)
	_cargar_ajenos()

func _usar_mcp() -> void:
	var nombre := _mcp_nombre.text.strip_edges()
	var herramienta := _mcp_herramienta.text.strip_edges()
	var args := _mcp_args.text.strip_edges()
	if nombre == "" or herramienta == "":
		_aviso("Para usar, hacen falta el nombre y la herramienta.", true)
		return
	if args == "":
		args = "{}"
	var respuesta := _nucleo(["mcp-usar", "--texto", nombre, "--herramienta", herramienta, "--args", args])
	if not bool(respuesta.get("ok", false)):
		var error := str(respuesta.get("error", "No se pudo usar."))
		var marca := error.find("#")
		if marca >= 0:
			var numero := ""
			for i in range(marca + 1, error.length()):
				var c := error.substr(i, 1)
				if c >= "0" and c <= "9":
					numero += c
				else:
					break
			if numero != "":
				_mcp_bandeja.text = numero
		_aviso(error, true)
		return
	_aviso(str(respuesta.get("texto", "Listo.")), false)

func _aceptar_bandeja() -> void:
	var id := _mcp_bandeja.text.strip_edges()
	if id == "":
		_aviso("Falta el número de la bandeja.", true)
		return
	var respuesta := _nucleo(["espacio", "resolver", "--id", id, "--aceptar", "si"])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo aceptar.")), true)
		return
	var resultado = respuesta.get("resultado", {})
	if typeof(resultado) == TYPE_DICTIONARY and str(resultado.get("texto", "")) != "":
		_aviso(str(resultado.get("texto")), false)
	else:
		_aviso("Quedó aceptado.", false)

func _panel() -> VBoxContainer:
	var panel := VBoxContainer.new()
	panel.size_flags_vertical = Control.SIZE_EXPAND_FILL
	panel.add_theme_constant_override("separation", 8)
	return panel

func _armar_aire() -> VBoxContainer:
	var panel := _panel()
	var titulo := Label.new()
	titulo.text = "Aire"
	titulo.add_theme_font_size_override("font_size", 22)
	panel.add_child(titulo)
	_espectro = Espectro.new()
	_espectro.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	panel.add_child(_espectro)
	_aire_lista = RichTextLabel.new()
	_aire_lista.bbcode_enabled = true
	_aire_lista.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_aire_lista.add_theme_color_override("default_color", Color("e6e6e8"))
	panel.add_child(_aire_lista)
	var pista := Label.new()
	pista.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	pista.add_theme_font_size_override("font_size", 13)
	pista.add_theme_color_override("font_color", Color("9a9ca4"))
	pista.text = "Una orden: radio, bluetooth, enlazar, soltar, banda, frecuencia, mover, retirar, wifi, escuchar, emitir, cerrar, callar. Emitir solo entra en una banda marcada emision o ambas. En el 2.4, «emitir … callar» cede el audio. La sesión queda anotada: no pulsa el PTT ni apaga el adaptador."
	panel.add_child(pista)
	var fila := HBoxContainer.new()
	fila.add_theme_constant_override("separation", 8)
	panel.add_child(fila)
	_aire_orden = LineEdit.new()
	_aire_orden.placeholder_text = "radio yaesu vhf"
	_aire_orden.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_aire_orden.custom_minimum_size = Vector2(0, 44)
	_aire_orden.text_submitted.connect(func(_t): _aire_ordenar())
	fila.add_child(_aire_orden)
	var boton := Button.new()
	boton.text = "Orden"
	boton.custom_minimum_size = Vector2(0, 44)
	boton.pressed.connect(_aire_ordenar)
	fila.add_child(boton)
	return panel

func _cargar_aire() -> void:
	_aire_lista.clear()
	_aire_lista.append_text("[color=#9a9ca4]…[/color]")
	_pedir_nucleo(PackedStringArray(["espacio", "ver", "--espacio", "aire"]), "_aire_listo", {"destino": "aire"}, "aire")

func _aire_listo(respuesta: Dictionary, _meta: Dictionary) -> void:
	if _modal_abierto != "aire":
		return
	_aire_lista.clear()
	if not bool(respuesta.get("ok", false)):
		_aire_lista.append_text(str(respuesta.get("error", "No pude abrir el aire.")))
		_espectro.poner([])
		return
	_espectro.poner(respuesta.get("marcas", []))
	var lineas: Array = respuesta.get("lineas", [])
	if lineas.is_empty():
		_aire_lista.append_text("[color=#9a9ca4]Todavía no hay nada acá.[/color]")
		return
	for linea in lineas:
		_aire_lista.append_text(str(linea) + "\n")

func _aire_ordenar() -> void:
	var frase := _aire_orden.text.strip_edges()
	if frase == "":
		_aviso("Falta la orden.", true)
		return
	var respuesta := _nucleo(["espacio", "aire_orden", "--texto", frase])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo.")), true)
		_cargar_aire()
		return
	_aire_orden.text = ""
	_aviso(str(respuesta.get("texto", "Listo.")), false)
	_cargar_aire()

func _ficha_organo(cual: String) -> Dictionary:
	match cual:
		"calendario":
			return {"titulo": "Calendario", "accion": "evento", "listo": "Quedó en el calendario.", "campos": [["fecha", "Fecha"], ["titulo", "Título"], ["hora", "Hora"]]}
		"salud":
			return {"titulo": "Salud", "accion": "salud", "listo": "Quedó en salud.", "campos": [["fecha", "Fecha"], ["tipo", "Tipo"], ["texto", "Valor"]]}
		"plata":
			return {"titulo": "Plata", "accion": "movimiento", "listo": "Quedó el movimiento.", "campos": [["fecha", "Fecha"], ["tipo", "gasto"], ["monto", "Monto"], ["texto", "Detalle"]]}
		"cuentas":
			return {"titulo": "Redes", "accion": "criba_extraer", "listo": "Quedó la criba.", "campos": [["red", "Red"], ["usuario", "Usuario"], ["peso", "1-12"], ["texto", "Posteo"]]}
		"mapa":
			return {"titulo": "Mapa", "accion": "lugar", "listo": "Quedó el lugar.", "campos": [["titulo", "Nombre"], ["tipo", "Tipo"], ["region", "Región"]]}
		"suenos":
			return {"titulo": "Sueños", "accion": "sonar", "listo": "Quedó el sueño.", "campos": [["texto", "El sueño"]]}
		"taller":
			return {"titulo": "Taller", "accion": "artefacto", "listo": "Quedó el artefacto.", "campos": [["titulo", "Título"], ["tipo", "Tipo"]]}
		"fragua":
			return {"titulo": "Fragua", "accion": "fragua_proponer", "listo": "Quedó la propuesta.", "campos": [["titulo", "Título"], ["texto", "Plan"]]}
		"criba":
			return {"titulo": "Criba", "accion": "hipotesis", "listo": "Quedó la hipótesis.", "campos": [["condicion", "Condición"], ["resultado", "Resultado"], ["metrica", "Métrica"]]}
		"academia":
			return {"titulo": "Academia", "accion": "dominio", "listo": "Quedó el dominio.", "campos": [["titulo", "Dominio"]]}
		"corpus":
			return {"titulo": "Corpus", "accion": "cuaderno", "listo": "Quedó el cuaderno.", "campos": [["titulo", "Cuaderno"]]}
		"revision":
			return {"titulo": "Para validar", "accion": "resolver", "listo": "Quedó aceptado.", "campos": [["id", "Número"]]}
		_:
			return {}

func _abrir_organo(cual: String) -> void:
	if cual == "mapa" or cual == "mapamundi":
		_abrir_mapa(cual)
		return
	var ficha := _ficha_organo(cual)
	_organo = cual
	if ficha.is_empty():
		_organos_titulo.text = _nombre_pagina(cual)
		for campo in _organo_campos:
			campo.visible = false
			campo.text = ""
		_mapa_scroll.visible = false
		_organos_lista.visible = true
		_organo_fila.visible = false
		_organo_pie.visible = false
		_cargar_organo()
		return
	_organos_titulo.text = str(ficha.get("titulo", ""))
	var campos: Array = ficha.get("campos", [])
	for i in _organo_campos.size():
		var campo: LineEdit = _organo_campos[i]
		if i < campos.size():
			campo.visible = true
			campo.placeholder_text = str(campos[i][1])
			campo.text = Time.get_date_string_from_system() if str(campos[i][0]) == "fecha" else ""
		else:
			campo.visible = false
			campo.text = ""
	var es_mapa := cual == "mapa"
	_mapa_scroll.visible = es_mapa
	_organos_lista.visible = not es_mapa
	_organo_fila.visible = not es_mapa
	_organo_pie.visible = cual == "cuentas"
	_organo_boton.text = "Cribar" if cual == "cuentas" else "Crear"
	if es_mapa:
		_abrir_mapa(cual)
		return
	_cargar_organo()

func _abrir_mapa(cual: String) -> void:
	_organo = cual
	_organos_titulo.text = "Mapamundi" if cual == "mapamundi" else "Mapa"
	for campo in _organo_campos:
		campo.visible = false
		campo.text = ""
	_organos_lista.visible = false
	_organo_fila.visible = false
	_organo_pie.visible = false
	_mapa_scroll.visible = true
	_mapa_lienzo.modo = "mundo" if cual == "mapamundi" else "lugar"
	_mapa_lienzo.ocupado = true
	_mapa_lienzo.movido = false
	_mapa_carta.clear()
	_mapa_carta.append_text("Abriendo…")
	_aviso("Abriendo el mapa…", false)
	_al_redimensionar()
	call_deferred("_pedir_mapa", cual)

func _pedir_mapa(cual: String) -> void:
	_mapa_gen += 1
	var gen := _mapa_gen
	var hilo := Thread.new()
	_mapa_hilos.append(hilo)
	hilo.start(_mapa_en_fondo.bind(cual, gen, hilo))

func _mapa_en_fondo(cual: String, gen: int, hilo: Thread) -> void:
	var mapa := _nucleo(PackedStringArray(["espacio", "ver", "--espacio", "mapa"]))
	var parte := {}
	var regiones := {}
	if cual == "mapamundi":
		regiones = _nucleo(PackedStringArray(["espacio", "ver", "--espacio", "mapamundi"]))
	else:
		parte = _nucleo(PackedStringArray(["espacio", "clima"]))
	call_deferred("_aplicar_mapa", cual, gen, mapa, parte, regiones, hilo)

func _aplicar_mapa(cual: String, gen: int, mapa: Dictionary, parte: Dictionary, regiones: Dictionary, hilo: Thread) -> void:
	_cerrar_hilo(hilo)
	if gen != _mapa_gen or (_organo != "mapa" and _organo != "mapamundi"):
		return
	_mapa_lienzo.ocupado = false
	if not bool(mapa.get("ok", false)):
		_mapa_carta.clear()
		_mapa_carta.append_text(str(mapa.get("error", "No pude abrir el mapa.")))
		_aviso(str(mapa.get("error", "No pude abrir el mapa.")), true)
		return
	var aqui: Dictionary = mapa.get("aqui", {})
	_mapa_puntos = mapa.get("puntos", [])
	_mapa_lienzo.modo = "mundo" if cual == "mapamundi" else "lugar"
	_mapa_lienzo.cargar(_mapa_puntos, aqui)
	_pintar_lugares()
	if cual == "mapamundi":
		_mapa_lienzo.ver_mundo()
		var lineas: Array = regiones.get("lineas", [])
		_mapa_carta.clear()
		if lineas.is_empty():
			_mapa_carta.append_text("Todavía no hay lugares con región.")
		else:
			for linea in lineas:
				_mapa_carta.append_text(str(linea) + "\n")
		_mapa_lienzo.resumen = str(aqui.get("nombre", "Mapamundi"))
		_mapa_lienzo.detalle = "Tocá un lugar para abrirlo."
		_mapa_lienzo.queue_redraw()
		_aviso("", false)
		return
	_pintar_parte({"texto": _texto_reloj(mapa), "reloj": mapa.get("reloj", {}), "lugar": str(aqui.get("nombre", "")), "ahora": {}}, false)
	if not bool(parte.get("ok", false)):
		_aviso(str(parte.get("error", "No llegué al clima.")), true)
		return
	_pintar_parte(parte, false)
	_pintar_otros(parte.get("otros", []))
	if parte.has("error"):
		_aviso(str(parte.get("error")), true)
	else:
		_aviso("", false)

func _cerrar_hilo(hilo: Thread) -> void:
	if hilo.is_started():
		hilo.wait_to_finish()
	_mapa_hilos.erase(hilo)

func _soltar_hilos_mapa() -> void:
	_mapa_gen += 1
	for hilo in _mapa_hilos.duplicate():
		if hilo is Thread:
			_cerrar_hilo(hilo)
	_mapa_hilos.clear()

func _cargar_organo() -> void:
	_organos_lista.clear()
	_organos_lista.append_text("[color=#9a9ca4]…[/color]")
	_pedir_nucleo(
		PackedStringArray(["espacio", "ver", "--espacio", _organo]),
		"_organo_listo",
		{"organo": _organo, "destino": _organo},
		"organo"
	)

func _organo_listo(respuesta: Dictionary, meta: Dictionary) -> void:
	if str(meta.get("organo", "")) != _organo:
		return
	_organos_lista.clear()
	if not bool(respuesta.get("ok", false)):
		_organos_lista.append_text(str(respuesta.get("error", "No pude abrir este espacio.")))
		return
	var lineas: Array = respuesta.get("lineas", [])
	if lineas.is_empty():
		_organos_lista.append_text("[color=#9a9ca4]Todavía no hay nada acá.[/color]")
		return
	for linea in lineas:
		_organos_lista.append_text(str(linea) + "\n")

func _crear_red() -> void:
	var red := _organo_campos[0].text.strip_edges()
	var usuario := _organo_campos[1].text.strip_edges()
	var peso := _organo_campos[2].text.strip_edges()
	var texto := _organo_campos[3].text.strip_edges()
	if red == "" or usuario == "" or texto == "":
		_aviso("La criba necesita red, usuario y posteo.", true)
		return
	var extraido := _nucleo(["espacio", "criba_extraer", "--red", red, "--usuario", usuario, "--texto", texto])
	if not bool(extraido.get("ok", false)):
		_aviso(str(extraido.get("error", "No se pudo extraer el posteo.")), true)
		return
	var id := str(extraido.get("id", ""))
	var bloque := ""
	if peso != "":
		var args: PackedStringArray = ["espacio", "criba_votar", "--id", id, "--peso", peso, "--quien", "lautaro"]
		var gesto := _organo_gesto.text.strip_edges()
		if gesto != "":
			args.append("--gesto")
			args.append(gesto)
		var lista := _organo_lista.text.strip_edges()
		if lista != "":
			args.append("--lista")
			args.append(lista)
		var dicho := _organo_nota.text.strip_edges()
		if gesto == "comentar" and dicho != "":
			args.append("--dicho")
			args.append(dicho)
		var votado := _nucleo(args)
		if not bool(votado.get("ok", false)):
			_aviso(str(votado.get("error", "No se pudo votar.")), true)
			return
		bloque = str(votado.get("bloque", ""))
	var nota := _organo_nota.text.strip_edges()
	if nota != "":
		var pie: PackedStringArray = ["espacio", "criba_notar", "--id", id, "--texto", nota]
		var entidad := _organo_entidad.text.strip_edges()
		if entidad != "":
			pie.append("--entidad")
			pie.append(entidad)
		var proyecto := _organo_proyecto.text.strip_edges()
		if proyecto != "":
			pie.append("--proyecto")
			pie.append(proyecto)
		var anotada := _nucleo(pie)
		if not bool(anotada.get("ok", false)):
			_aviso(str(anotada.get("error", "No se pudo guardar la nota al pie.")), true)
			return
	for i in [1, 2, 3]:
		_organo_campos[i].text = ""
	_organo_gesto.text = ""
	_organo_lista.text = ""
	_organo_nota.text = ""
	_organo_entidad.text = ""
	_organo_proyecto.text = ""
	if bloque == "":
		_aviso("Quedó para la criba del día.", false)
	elif bloque == "silenciar":
		_aviso("1–3. Quedó silenciado en %s." % red, false)
	elif bloque == "agregar":
		_aviso("4–6. Quedó agregado y no pasa nada más.", false)
	elif bloque == "boost":
		_aviso("7–9. Quedó la orden de boost.", false)
	else:
		_aviso("10–12. Quedó la selección fina.", false)
	_cargar_organo()

func _crear_organo() -> void:
	if _organo == "cuentas":
		_crear_red()
		return
	var ficha := _ficha_organo(_organo)
	if ficha.is_empty():
		return
	var campos: Array = ficha.get("campos", [])
	var args: PackedStringArray = ["espacio", str(ficha.get("accion", ""))]
	for i in campos.size():
		var clave := str(campos[i][0])
		var valor := _organo_campos[i].text.strip_edges()
		if valor == "" and clave != "hora":
			_aviso("Falta %s." % str(campos[i][1]), true)
			return
		if clave == "id":
			args.append("--id")
			args.append(valor)
			args.append("--aceptar")
			args.append("si")
		elif valor != "":
			args.append("--" + clave)
			args.append(valor)
	var respuesta := _nucleo(args)
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo crear.")), true)
		return
	for i in campos.size():
		if str(campos[i][0]) != "fecha":
			_organo_campos[i].text = ""
	_aviso(str(ficha.get("listo", "Quedó.")), false)
	_cargar_organo()

func _mostrar(cual: String) -> void:
	if _cajon:
		_cajon.visible = true
	var base := cual == "hoy" or cual == "tv" or cual == "archivo" or cual == "vida" or cual == "liga" or cual == "mcp" or cual == "perfil" or cual == "aire"
	_hoy.visible = cual == "hoy" or cual == "tv"
	_archivo.visible = cual == "archivo"
	_vida.visible = cual == "vida"
	_liga.visible = cual == "liga"
	_mcp.visible = cual == "mcp"
	_perfil.visible = cual == "perfil"
	_aire.visible = cual == "aire"
	_organos.visible = not base
	if not base:
		_abrir_organo(cual)
	if cual == "archivo":
		_buscar_archivo()
	if cual == "vida":
		_cargar_vida()
	if cual == "liga":
		_cargar_liga()
	if cual == "perfil":
		_cargar_perfil()
	if cual == "mcp":
		_cargar_mcp()
	if cual == "aire":
		_cargar_aire()
		_aire_orden.grab_focus()
	if cual == "hoy" or cual == "tv":
		_cargar_dia()
		var es_tele := cual == "tv"
		if _historial:
			_historial.visible = not es_tele
		if _fila_decir:
			_fila_decir.visible = not es_tele
		if _titulo:
			_titulo.visible = not es_tele
		if _dia:
			_dia.visible = not es_tele
		if _nota and _nota.get_parent():
			_nota.get_parent().visible = not es_tele
		if es_tele:
			_ver_tv()
		else:
			if _historial:
				_historial.clear()
				_historial.append_text("[color=#9a9ca4]…[/color]")
			_pedir_nucleo(PackedStringArray(["historial"]), "_historial_hoy_listo", {"destino": "hoy"}, "historial_hoy")
			_texto.grab_focus()

func _historial_hoy_listo(dato: Dictionary, _meta: Dictionary) -> void:
	if _modal_abierto != "hoy":
		return
	_pintar(dato)

func _abrir() -> void:
	if _espacio_abierto:
		_cargar_menu_estado()
		if _menu and _menu.visible:
			_pintar_menu(_menu_donde)
		return
	var abierto := _nucleo(["abrir"])
	if not bool(abierto.get("ok", false)):
		_aviso(str(abierto.get("error", "No pude abrir el espacio.")), true)
		return
	_espacio_abierto = true
	_titulo.text = str(abierto.get("trato", "Lautaro"))
	_cargar_menu_estado()
	if _menu and _menu.visible:
		_pintar_menu(_menu_donde)
	# Rutinas / tele / mesa: fuera del camino crítico del menú.
	_pedir_nucleo(PackedStringArray(["rutinas"]), "_rutinas_listas", {})
	call_deferred("_fijar_titulo")

func _conectar_tv(id: String = "") -> void:
	_aviso("Buscando una tele cerca…", false)
	var args: PackedStringArray = ["espacio", "tv_conectar"]
	if id != "":
		args.append("--id")
		args.append(id)
	_pintar_teles(_nucleo(args))

func _pintar_teles(respuesta: Dictionary) -> void:
	for hijo in _tv_opciones.get_children():
		hijo.queue_free()
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No pude buscar la tele.")), true)
		return
	if bool(respuesta.get("conectado", false)):
		var nombre := str(respuesta.get("nombre", ""))
		_tv_estado.text = "%s · %s" % [nombre, str(respuesta.get("anfitrion", ""))]
		_poner_marca_tv(nombre)
		_aviso("Conectada: %s." % nombre, false)
		return
	var teles: Array = respuesta.get("televisores", [])
	if teles.is_empty():
		_tv_estado.text = "No hay una tele cerca."
		_aviso("No hay una tele cerca.", true)
		return
	_tv_estado.text = "Hay más de una."
	_aviso("Elegí la tele.", false)
	for tele in teles:
		var boton := Button.new()
		boton.text = "%s · %s" % [str(tele.get("nombre", "")), str(tele.get("anfitrion", ""))]
		var cual := str(tele.get("id", ""))
		boton.pressed.connect(_conectar_tv.bind(cual))
		_tv_opciones.add_child(boton)

func _ver_tv() -> void:
	_pedir_nucleo(PackedStringArray(["espacio", "tv_ver"]), "_tv_ver_listo", {"destino": "tv"}, "tv_ver")

func _tv_ver_listo(respuesta: Dictionary, _meta: Dictionary) -> void:
	if _modal_abierto != "tv":
		return
	if bool(respuesta.get("ok", false)) and bool(respuesta.get("conectado", false)):
		var nombre := str(respuesta.get("nombre", ""))
		_tv_estado.text = "%s · %s" % [nombre, str(respuesta.get("anfitrion", ""))]
		_poner_marca_tv(nombre)

func _poner_marca_tv(_nombre: String) -> void:
	if _tv_marca == null:
		return
	_tv_marca.text = "Conectar TV"

func _abrir_menu_tv() -> void:
	if _tv_menu == null:
		return
	if _tv_menu.visible:
		_tv_menu.visible = false
		return
	_armar_opciones_tv()
	_tv_menu.visible = true

func _armar_opciones_tv() -> void:
	_tv_menu.offset_top = -248
	_tv_menu.offset_left = -340
	_vaciar(_tv_menu_caja)
	_opcion_tv("Streamear Deprocast", _streamear_deprocast.bind(""))
	_opcion_tv("Pantalla o video", _abrir_pantalla_o_video)
	_opcion_tv("Parar", _parar_desde_menu)

func _abrir_pantalla_o_video() -> void:
	_tv_menu.offset_top = -430
	_tv_menu.offset_left = -420
	_vaciar(_tv_menu_caja)
	_opcion_tv("Pantalla", _transmitir_pantalla.bind(""))
	if _tv_video != "":
		_opcion_tv(_tv_video.get_file(), _transmitir_cargado.bind(""))
	_opcion_tv("Cargar video", _cargar_video_tv)
	var enlace := LineEdit.new()
	enlace.placeholder_text = "Enlace del video"
	enlace.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	enlace.text_submitted.connect(_enviar_enlace_tv)
	_tv_menu_caja.add_child(enlace)
	_opcion_tv("Volver", _armar_opciones_tv)
	_tv_menu.visible = true

func _transmitir_pantalla(id: String = "") -> void:
	var pantalla := DisplayServer.window_get_current_screen()
	var origen := DisplayServer.screen_get_position(pantalla)
	var tam := DisplayServer.screen_get_size(pantalla)
	var ancho := tam.x - tam.x % 2
	var alto := tam.y - tam.y % 2
	_aviso("Pasando la pantalla…", false)
	var args: PackedStringArray = ["espacio", "tv_streamear", "--x", str(origen.x), "--y", str(origen.y), "--ancho", str(ancho), "--alto", str(alto), "--puntero", "si"]
	if id != "":
		args.append("--id")
		args.append(id)
	var respuesta := _nucleo(args)
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo pasar la pantalla.")), true)
		return
	if not bool(respuesta.get("conectado", false)):
		_ofrecer_teles(respuesta, _transmitir_pantalla)
		return
	_tv_menu.visible = false
	_aviso("La tele está mirando la pantalla.", false)

func _cargar_video_tv() -> void:
	if _tv_dialogo:
		_tv_dialogo.popup_centered_ratio(0.6)

func _video_tv_elegido(ruta: String) -> void:
	_tv_video = ruta
	_transmitir_cargado("")

func _transmitir_cargado(id: String = "") -> void:
	if _tv_video == "":
		_aviso("No hay un video cargado.", true)
		return
	_mandar_medio(id, "", _tv_video)

func _enviar_enlace_tv(texto: String) -> void:
	var limpio := texto.strip_edges()
	if limpio == "":
		_aviso("Falta el enlace.", true)
		return
	if limpio.begins_with("http://") or limpio.begins_with("https://"):
		_mandar_medio("", limpio, "")
	else:
		_tv_video = limpio
		_mandar_medio("", "", limpio)

func _mandar_medio(id: String, url: String, archivo: String) -> void:
	var ver := _nucleo(["espacio", "tv_ver"])
	var conectada := bool(ver.get("ok", false)) and bool(ver.get("conectado", false))
	if id != "" or not conectada:
		var alta: PackedStringArray = ["espacio", "tv_conectar"]
		if id != "":
			alta.append("--id")
			alta.append(id)
		var conexion := _nucleo(alta)
		if not bool(conexion.get("ok", false)):
			_aviso(str(conexion.get("error", "No pude conectar la tele.")), true)
			return
		if not bool(conexion.get("conectado", false)):
			_vaciar(_tv_menu_caja)
			var teles: Array = conexion.get("televisores", [])
			if teles.is_empty():
				_aviso("No hay una tele cerca.", true)
				return
			for tele in teles:
				var cual := str(tele.get("id", ""))
				_opcion_tv("%s · %s" % [str(tele.get("nombre", "")), str(tele.get("anfitrion", ""))], _mandar_medio.bind(cual, url, archivo))
			_tv_menu.visible = true
			_aviso("Elegí la tele.", false)
			return
	_aviso("Pasando el video…", false)
	var args: PackedStringArray = ["espacio", "tv_reproducir"]
	if url != "":
		args.append("--url")
		args.append(url)
	else:
		args.append("--archivo")
		args.append(archivo)
	var respuesta := _nucleo(args)
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo pasar el video.")), true)
		return
	_tv_menu.visible = false
	_aviso("El video está en %s." % str(respuesta.get("nombre", "la tele")), false)

func _ofrecer_teles(respuesta: Dictionary, seguir: Callable) -> void:
	_vaciar(_tv_menu_caja)
	var teles: Array = respuesta.get("televisores", [])
	if teles.is_empty():
		_aviso("No hay una tele cerca.", true)
		return
	for tele in teles:
		var cual := str(tele.get("id", ""))
		_opcion_tv("%s · %s" % [str(tele.get("nombre", "")), str(tele.get("anfitrion", ""))], seguir.bind(cual))
	_tv_menu.visible = true
	_aviso("Elegí la tele.", false)

func _opcion_tv(texto: String, accion: Callable) -> void:
	var etiqueta := _marca_chica(texto)
	etiqueta.add_theme_font_size_override("font_size", 16)
	etiqueta.gui_input.connect(func(event: InputEvent):
		if _es_clic(event):
			accion.call()
	)
	_tv_menu_caja.add_child(etiqueta)

func _streamear_deprocast(id: String = "") -> void:
	var pos := DisplayServer.window_get_position()
	var tam := DisplayServer.window_get_size()
	var ancho := tam.x - tam.x % 2
	var alto := tam.y - tam.y % 2
	if ancho < 2 or alto < 2:
		_aviso("No veo la ventana de Deprocast.", true)
		return
	_aviso("La tele está mirando Deprocast…", false)
	var args: PackedStringArray = ["espacio", "tv_streamear", "--x", str(pos.x), "--y", str(pos.y), "--ancho", str(ancho), "--alto", str(alto)]
	if id != "":
		args.append("--id")
		args.append(id)
	var respuesta := _nucleo(args)
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo streamear.")), true)
		return
	if not bool(respuesta.get("conectado", false)):
		_vaciar(_tv_menu_caja)
		var teles: Array = respuesta.get("televisores", [])
		if teles.is_empty():
			_aviso("No hay una tele cerca.", true)
			return
		for tele in teles:
			var cual := str(tele.get("id", ""))
			_opcion_tv("%s · %s" % [str(tele.get("nombre", "")), str(tele.get("anfitrion", ""))], _streamear_deprocast.bind(cual))
		_tv_menu.visible = true
		_aviso("Elegí la tele.", false)
		return
	_tv_menu.visible = false
	_poner_marca_tv("TV")
	_aviso("La tele está mirando Deprocast.", false)

func _parar_desde_menu() -> void:
	_parar_tv()
	if _tv_menu:
		_tv_menu.visible = false

func _pasar_tv() -> void:
	var texto := _tv_enlace.text.strip_edges()
	if texto == "":
		_aviso("Falta el enlace o el archivo.", true)
		return
	var args: PackedStringArray = ["espacio", "tv_reproducir"]
	if texto.begins_with("http://") or texto.begins_with("https://"):
		args.append("--url")
	else:
		args.append("--archivo")
	args.append(texto)
	_aviso("Pasando a la tele…", false)
	var respuesta := _nucleo(args)
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo pasar.")), true)
		return
	_aviso("Está en %s." % str(respuesta.get("nombre", "la tele")), false)

func _parar_tv() -> void:
	var respuesta := _nucleo(["espacio", "tv_parar"])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo parar.")), true)
		return
	_aviso("Paró.", false)

func _cargar_dia() -> void:
	_pedir_nucleo(PackedStringArray(["dia"]), "_dia_listo", {"destino": _modal_abierto}, "dia")

func _dia_listo(hoy: Dictionary, _meta: Dictionary) -> void:
	if _modal_abierto != "hoy" and _modal_abierto != "tv":
		return
	if bool(hoy.get("ok", false)):
		var lineas: PackedStringArray = []
		lineas.append(str(hoy.get("titulo", "")))
		for evento in hoy.get("agenda", []):
			lineas.append(str(evento))
		_dia.text = "\n".join(lineas)
		_nota.text = str(hoy.get("nota", ""))

func _cargar_perfil() -> void:
	_pedir_nucleo(PackedStringArray(["perfil"]), "_perfil_listo", {"destino": "perfil"}, "perfil")

func _perfil_listo(dato: Dictionary, _meta: Dictionary) -> void:
	if _modal_abierto != "perfil":
		return
	if not bool(dato.get("ok", false)):
		_aviso(str(dato.get("error", "No pude abrir el perfil.")), true)
		return
	_nombre_cuenta.text = str(dato.get("nombre", ""))
	_trato.text = str(dato.get("trato", "Lautaro"))
	_titulo.text = _trato.text
	if bool(dato.get("nan", false)):
		_nan_estado.text = "NaN está vinculado. La clave queda en el espacio y no se muestra."
	else:
		_nan_estado.text = "NaN no está vinculado. Pegá la clave y apretá Vincular."

func _guardar_nota() -> void:
	var respuesta := _nucleo(["dia", "--texto", _nota.text])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo anotar el día.")), true)
		return
	_aviso("Quedó la nota del día.", false)

func _guardar_trato() -> void:
	var texto := _trato.text.strip_edges()
	if texto == "":
		_aviso("El trato está vacío.", true)
		return
	var respuesta := _nucleo(["trato", "--texto", texto])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo guardar el trato.")), true)
		return
	_trato.text = str(respuesta.get("trato", texto))
	_titulo.text = _trato.text
	_aviso("A partir de ahora se dirige a usted como %s." % _trato.text, false)

func _vincular_nan() -> void:
	var clave := _nan_clave.text.strip_edges()
	if clave == "":
		_aviso("Falta la clave de NaN.", true)
		return
	OS.set_environment("DEPROCAST_NAN_CLAVE", clave)
	var respuesta := _nucleo(["nan", "vincular"])
	OS.set_environment("DEPROCAST_NAN_CLAVE", "")
	_nan_clave.text = ""
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo vincular NaN.")), true)
		return
	_cargar_perfil()
	_aviso("NaN quedó vinculado.", false)

func _olvidar_nan() -> void:
	var respuesta := _nucleo(["nan", "olvidar"])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo quitar NaN.")), true)
		return
	_cargar_perfil()
	_aviso("NaN quedó desvinculado.", false)

func _al_enviar() -> void:
	var texto := _texto.text.strip_edges()
	if texto == "":
		return
	_aviso("…", false)
	var respuesta := _nucleo(["decir", "--texto", texto])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo enviar.")), true)
		return
	_texto.text = ""
	_aviso("", false)
	_pintar(_nucleo(["historial"]))

func _elegir_archivo() -> void:
	_dialogo.popup_centered_ratio(0.6)

func _process(delta: float) -> void:
	if _import_pid < 0:
		return
	_import_espera += delta
	if _import_espera < 0.4:
		return
	_import_espera = 0.0
	var dato := _leer_avance()
	var corriendo := OS.is_process_running(_import_pid)
	if dato.is_empty():
		if not corriendo:
			_import_pid = -1
			_aviso("El núcleo no respondió la importación.", true)
		return
	if bool(dato.get("listo", false)) or not corriendo:
		_import_pid = -1
		if bool(dato.get("ok", false)):
			_aviso("Entró el estado: %s filas." % str(dato.get("filas", "")), false)
			_buscar_archivo()
			_cargar_vida()
		else:
			_aviso(str(dato.get("error", "No se pudo importar el estado.")), true)
	else:
		_aviso("Importando %s · %s filas…" % [str(dato.get("tabla", "")), str(dato.get("filas", ""))], false)

func _archivo_elegido(ruta: String) -> void:
	if ruta.get_extension().to_lower() == "json":
		_empezar_importar(ruta)
		return
	var respuesta := _nucleo(["ingerir", "--archivo", ruta])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo abrir el archivo.")), true)
		return
	var piezas: Array = respuesta.get("piezas", [])
	_aviso("Entraron %s piezas." % str(piezas.size()), false)
	_buscar_archivo()

func _al_archivo() -> void:
	var texto := _busqueda.text.strip_edges()
	if texto == "":
		texto = _texto.text.strip_edges()
	if texto == "":
		_aviso("Escribí la nota en Buscar, o en Hoy.", true)
		return
	var pieza := _nucleo(["ingerir", "--texto", texto])
	if not bool(pieza.get("ok", false)):
		_aviso(str(pieza.get("error", "No se pudo guardar en el archivo.")), true)
		return
	_busqueda.text = ""
	_aviso("Quedó en el archivo [#%s]." % str(pieza.get("id", "")), false)
	_buscar_archivo()

func _buscar_archivo() -> void:
	var consulta := _busqueda.text.strip_edges()
	var args: PackedStringArray = ["listar"]
	if consulta != "":
		args.append("--texto")
		args.append(consulta)
	_lista.clear()
	_lista.append_text("[color=#9a9ca4]…[/color]")
	_pedir_nucleo(args, "_archivo_listo", {"destino": "archivo"}, "archivo")

func _archivo_listo(dato: Dictionary, _meta: Dictionary) -> void:
	if _modal_abierto != "archivo":
		return
	_lista.clear()
	if not bool(dato.get("ok", false)):
		_lista.append_text(str(dato.get("error", "No pude leer el archivo.")))
		return
	var piezas: Array = dato.get("piezas", [])
	if piezas.is_empty():
		_lista.append_text("[color=#9a9ca4]El archivo está vacío.[/color]")
		return
	for p in piezas:
		_lista.append_text("[color=#c4a062][b]%s[/b] [#%s] · %s · %s[/color]\n%s\n\n" % [str(p.get("titulo", "")), str(p.get("id", "")), str(p.get("fuente", "")), str(p.get("nivel", "")), str(p.get("extracto", ""))])

func _pintar(dato: Dictionary) -> void:
	_historial.clear()
	if not bool(dato.get("ok", false)):
		_historial.append_text(str(dato.get("error", "No pude leer el historial.")))
		return
	var mensajes: Array = dato.get("mensajes", [])
	if mensajes.is_empty():
		_historial.append_text("[color=#9a9ca4]Todavía no hay turnos.[/color]")
		return
	for m in mensajes:
		var rol := str(m.get("rol", ""))
		var quien := _titulo.text if rol == "operador" else "Mastropiero"
		var color := "#e6e6e8" if rol == "operador" else "#c4a062"
		_historial.append_text("[color=%s][b]%s[/b][/color]\n%s\n\n" % [color, quien, str(m.get("texto", ""))])

func _empezar_importar(ruta: String) -> void:
	if _import_pid >= 0 and OS.is_process_running(_import_pid):
		_aviso("Ya estoy importando.", true)
		return
	var bin := _ruta_nucleo()
	if bin == "":
		_aviso("No está el núcleo. En nucleo/, corré cargo build.", true)
		return
	if FileAccess.file_exists(_avance):
		DirAccess.remove_absolute(_avance)
	_import_pid = OS.create_process(bin, PackedStringArray(["importar", "--archivo", ruta, "--avance", _avance, "--forzar"]), false)
	_import_espera = 0.0
	if _import_pid < 0:
		_aviso("No pude arrancar la importación.", true)
		return
	_aviso("Importando el estado…", false)

func _leer_avance() -> Dictionary:
	if not FileAccess.file_exists(_avance):
		return {}
	var archivo := FileAccess.open(_avance, FileAccess.READ)
	if archivo == null:
		return {}
	var dato = JSON.parse_string(archivo.get_as_text())
	if typeof(dato) != TYPE_DICTIONARY:
		return {}
	return dato

func _aviso(texto: String, error: bool) -> void:
	if _estado:
		_estado.text = texto
		_estado.add_theme_color_override("font_color", Color("d27272") if error else Color("c4a062"))
	if texto != "" and _voz and (_cajon == null or not _cajon.visible):
		_poner_linea(texto, error)

func _clave_nucleo(args: PackedStringArray) -> String:
	return " ".join(args)

func _es_lectura_nucleo(args: PackedStringArray) -> bool:
	if args.is_empty():
		return false
	var cmd := str(args[0])
	match cmd:
		"abrir", "historial", "perfil", "mesa", "misiones", "memoria", "entidades", "roster", "tareas", "mcp-ficha", "mcp-ajenos", "listar":
			return true
		"menu":
			return args.size() == 1
		"dia":
			return args.size() == 1
		"espacio":
			if args.size() < 2:
				return false
			var accion := str(args[1])
			return accion == "ver" or accion == "tv_ver" or accion == "clima"
		_:
			return false

func _cache_leer(clave: String) -> Dictionary:
	_nucleo_mutex.lock()
	var entrada = _nucleo_cache.get(clave, null)
	_nucleo_mutex.unlock()
	if typeof(entrada) != TYPE_DICTIONARY:
		return {}
	if Time.get_ticks_msec() - int(entrada.get("t", 0)) > _CACHE_MS:
		return {}
	var dato = entrada.get("dato", {})
	return dato if typeof(dato) == TYPE_DICTIONARY else {}

func _cache_guardar(clave: String, dato: Dictionary) -> void:
	_nucleo_mutex.lock()
	_nucleo_cache[clave] = {"t": Time.get_ticks_msec(), "dato": dato.duplicate(true)}
	_nucleo_mutex.unlock()

func _cache_invalidar() -> void:
	_nucleo_mutex.lock()
	_nucleo_cache.clear()
	_nucleo_mutex.unlock()

func _nucleo(args: PackedStringArray) -> Dictionary:
	var bin := _ruta_nucleo()
	if bin == "":
		return {"ok": false, "error": "No está el núcleo. En nucleo/, corré cargo build."}
	var clave := _clave_nucleo(args)
	var lectura := _es_lectura_nucleo(args)
	if lectura:
		var cached := _cache_leer(clave)
		if not cached.is_empty():
			return cached.duplicate(true)
	var salida: Array = []
	var codigo := OS.execute(bin, args, salida, true)
	var texto := ""
	for linea in salida:
		if texto != "":
			texto += "\n"
		texto += str(linea)
	texto = texto.strip_edges()
	if texto == "":
		return {"ok": false, "error": "El núcleo no respondió (código %s)." % codigo}
	var dato = JSON.parse_string(texto)
	if typeof(dato) != TYPE_DICTIONARY:
		return {"ok": false, "error": texto}
	if lectura and bool(dato.get("ok", false)):
		_cache_guardar(clave, dato)
	elif not lectura:
		_cache_invalidar()
	return dato

func _siguiente_pedido(slot: String) -> int:
	var gen := int(_pedido_gen.get(slot, 0)) + 1
	_pedido_gen[slot] = gen
	return gen

func _pedido_vigente(slot: String, gen: int) -> bool:
	return int(_pedido_gen.get(slot, 0)) == gen

func _pedir_nucleo(args: PackedStringArray, callback: String, meta: Dictionary = {}, slot: String = "") -> void:
	var clave := slot if slot != "" else callback
	var gen := _siguiente_pedido(clave)
	var payload := meta.duplicate(true)
	payload["_slot"] = clave
	payload["_gen"] = gen
	var hilo := Thread.new()
	_carga_hilos.append(hilo)
	hilo.start(_nucleo_en_fondo.bind(args, callback, gen, payload, hilo))

func _nucleo_en_fondo(args: PackedStringArray, callback: String, gen: int, meta: Dictionary, hilo: Thread) -> void:
	var dato := _nucleo(args)
	call_deferred("_nucleo_fondo_listo", callback, gen, dato, meta, hilo)

func _nucleo_fondo_listo(callback: String, gen: int, dato: Dictionary, meta: Dictionary, hilo: Thread) -> void:
	if hilo != null and hilo.is_started():
		hilo.wait_to_finish()
	_carga_hilos.erase(hilo)
	var slot := str(meta.get("_slot", callback))
	if not _pedido_vigente(slot, gen):
		return
	var destino := str(meta.get("destino", ""))
	if destino != "" and destino != _modal_abierto:
		return
	if callback != "" and has_method(callback):
		call(callback, dato, meta)

func _rutinas_listas(_respuesta: Dictionary, _meta: Dictionary) -> void:
	pass

func _armar_mapa() -> void:
	_mapa_scroll = ScrollContainer.new()
	_mapa_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_mapa_scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_mapa_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_mapa_scroll.visible = false
	_organos.add_child(_mapa_scroll)
	_mapa_caja = VBoxContainer.new()
	_mapa_caja.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_mapa_caja.add_theme_constant_override("separation", 10)
	_mapa_scroll.add_child(_mapa_caja)
	_mapa_scroll.resized.connect(func(): _mapa_caja.custom_minimum_size = Vector2(_mapa_scroll.size.x, 0))
	_mapa_lienzo = Lienzo.new()
	_mapa_lienzo.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_mapa_lienzo.custom_minimum_size = Vector2(0, 360)
	_mapa_lienzo.eligio.connect(_abrir_punto)
	_mapa_caja.add_child(_mapa_lienzo)
	_mapa_carta = RichTextLabel.new()
	_mapa_carta.bbcode_enabled = true
	_mapa_carta.fit_content = true
	_mapa_carta.scroll_active = false
	_mapa_carta.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_mapa_carta.add_theme_color_override("default_color", Color("e6e6e8"))
	_mapa_carta.custom_minimum_size = Vector2(0, 120)
	_mapa_buscar = LineEdit.new()
	_mapa_buscar.placeholder_text = "Ciudad, barrio o lugar"
	_mapa_buscar.custom_minimum_size = Vector2(0, 48)
	_mapa_buscar.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_mapa_buscar.text_submitted.connect(func(_t): _buscar_clima())
	_mapa_caja.add_child(_mapa_buscar)
	var acciones := HFlowContainer.new()
	acciones.add_theme_constant_override("h_separation", 8)
	acciones.add_theme_constant_override("v_separation", 8)
	_mapa_caja.add_child(acciones)
	for par in [["Clima", "_buscar_clima"], ["Dejar en el mapa", "_dejar_lugar"], ["Estoy acá", "_marcar_aca"], ["+", "_mapa_mas"], ["−", "_mapa_menos"], ["Vos", "_mapa_vos"], ["Todo", "_mapa_todo"]]:
		var boton := Button.new()
		boton.text = str(par[0])
		boton.custom_minimum_size = Vector2(88, 48)
		var cual := str(par[1])
		boton.pressed.connect(_accion_mapa.bind(cual))
		acciones.add_child(boton)
	_mapa_otros = HFlowContainer.new()
	_mapa_otros.add_theme_constant_override("h_separation", 8)
	_mapa_otros.add_theme_constant_override("v_separation", 8)
	_mapa_caja.add_child(_mapa_otros)
	_mapa_caja.add_child(_mapa_carta)
	_mapa_lugares = VBoxContainer.new()
	_mapa_lugares.add_theme_constant_override("separation", 8)
	_mapa_caja.add_child(_mapa_lugares)
	_mapa_caja.move_child(_mapa_carta, 1)

func _accion_mapa(cual: String) -> void:
	match cual:
		"_buscar_clima":
			_buscar_clima()
		"_dejar_lugar":
			_dejar_lugar()
		"_marcar_aca":
			_marcar_aca()
		"_mapa_mas":
			_mapa_lienzo.acercar()
		"_mapa_menos":
			_mapa_lienzo.alejar()
		"_mapa_vos":
			_mapa_lienzo.ver_aca()
		"_mapa_todo":
			_mapa_lienzo.ver_todo()

func _cargar_mapa() -> void:
	_pedir_mapa("mapa")

func _texto_reloj(respuesta: Dictionary) -> String:
	var aqui: Dictionary = respuesta.get("aqui", {})
	var reloj: Dictionary = respuesta.get("reloj", {})
	var nota := str(aqui.get("nota", ""))
	var lugar := str(aqui.get("nombre", ""))
	var pais := str(aqui.get("pais", ""))
	var donde := lugar if pais == "" else lugar + ", " + pais
	return "%s · %s, %s (UTC%s).\n%s" % [donde, str(reloj.get("titulo", "")), str(reloj.get("hora", "")), str(reloj.get("offset", "")), nota]

func _pedir_clima(consulta: String) -> void:
	if _organo != "mapa" and _organo != "mapamundi":
		return
	_mapa_lienzo.ocupado = true
	_aviso("Buscando el clima…", false)
	_mapa_gen += 1
	var gen := _mapa_gen
	var hilo := Thread.new()
	_mapa_hilos.append(hilo)
	hilo.start(_clima_en_fondo.bind(consulta, gen, hilo))

func _clima_en_fondo(consulta: String, gen: int, hilo: Thread) -> void:
	var args: PackedStringArray = ["espacio", "clima"]
	if consulta != "":
		args.append("--consulta")
		args.append(consulta)
	var parte := _nucleo(args)
	call_deferred("_aplicar_clima", consulta != "", gen, parte, hilo)

func _aplicar_clima(es_busqueda: bool, gen: int, parte: Dictionary, hilo: Thread) -> void:
	_cerrar_hilo(hilo)
	if gen != _mapa_gen or (_organo != "mapa" and _organo != "mapamundi"):
		return
	_mapa_lienzo.ocupado = false
	if not bool(parte.get("ok", false)):
		_aviso(str(parte.get("error", "No llegué al clima.")), true)
		return
	_pintar_parte(parte, es_busqueda)
	if es_busqueda and parte.get("lat") != null:
		_mapa_lienzo.poner_busqueda({"nombre": str(parte.get("lugar", "")), "lat": parte.get("lat"), "lon": parte.get("lon")})
	_pintar_otros(parte.get("otros", []))
	if parte.has("error"):
		_aviso(str(parte.get("error")), true)
	else:
		_aviso("", false)

func _pintar_parte(parte: Dictionary, _es_busqueda: bool) -> void:
	var texto := str(parte.get("texto", ""))
	_mapa_carta.clear()
	var cuerpo := ""
	var primero := true
	for linea in texto.split("\n"):
		if linea == "":
			cuerpo += "\n"
			continue
		if primero:
			cuerpo += "[font_size=22][b]" + _bb(linea) + "[/b][/font_size]\n"
			primero = false
		else:
			cuerpo += _bb(linea) + "\n"
	var alto := clampi(texto.split("\n").size() * 28 + 16, 96, 1600)
	_mapa_carta.custom_minimum_size = Vector2(0, alto)
	_mapa_carta.append_text(cuerpo)
	var reloj: Dictionary = parte.get("reloj", {})
	var ahora: Dictionary = parte.get("ahora", {})
	_mapa_lienzo.resumen = "%s · %s" % [str(parte.get("lugar", "")), str(reloj.get("hora", ""))]
	if ahora.is_empty():
		_mapa_lienzo.detalle = str(parte.get("nota", ""))
	else:
		_mapa_lienzo.detalle = "%s° · %s" % [_entero(ahora.get("temperatura")), str(ahora.get("estado", ""))]
		if ahora.get("viento") != null:
			_mapa_lienzo.detalle += " · %s km/h" % _entero(ahora.get("viento"))
	_mapa_lienzo.queue_redraw()

func _pintar_otros(otros: Array) -> void:
	for hijo in _mapa_otros.get_children():
		hijo.queue_free()
	for otro in otros:
		if typeof(otro) != TYPE_DICTIONARY:
			continue
		var boton := Button.new()
		boton.text = "%s · %s" % [str(otro.get("nombre", "")), str(otro.get("pais", ""))]
		boton.custom_minimum_size = Vector2(0, 44)
		var consulta := "%s, %s, %s" % [str(otro.get("nombre", "")), str(otro.get("region", "")), str(otro.get("pais", ""))]
		boton.pressed.connect(_pedir_clima.bind(consulta))
		_mapa_otros.add_child(boton)

func _pintar_lugares() -> void:
	for hijo in _mapa_lugares.get_children():
		hijo.queue_free()
	if _mapa_puntos.is_empty():
		var vacio := Label.new()
		vacio.text = "Todavía no hay lugares. Buscá uno y dejaló en el mapa."
		vacio.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		vacio.add_theme_color_override("font_color", Color("9a9ca4"))
		_mapa_lugares.add_child(vacio)
		return
	for i in _mapa_puntos.size():
		var punto: Dictionary = _mapa_puntos[i]
		var boton := Button.new()
		boton.alignment = HORIZONTAL_ALIGNMENT_LEFT
		boton.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		boton.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		boton.custom_minimum_size = Vector2(0, 72)
		boton.add_theme_font_size_override("font_size", 16)
		var linea := str(punto.get("nombre", ""))
		var tipo := str(punto.get("tipo", ""))
		var region := str(punto.get("region", ""))
		if tipo != "":
			linea += " · " + tipo
		if region != "":
			linea += "\n" + region
		if punto.get("lat") == null:
			linea += "\nSin coordenadas. Tocá para ubicarlo."
		else:
			var km := _km(_mapa_lienzo.aqui, punto)
			if km >= 0.0:
				linea += "\nA %s km de vos." % _km_texto(km)
		boton.text = linea
		boton.pressed.connect(_al_tarjeta.bind(i))
		_mapa_lugares.add_child(boton)

func _abrir_punto(indice: int) -> void:
	if indice == -2:
		var aca: Dictionary = _mapa_lienzo.aqui
		var nombre := str(aca.get("nombre", "Vos"))
		var region := str(aca.get("region", ""))
		_mapa_carta.clear()
		var cuerpo := "[font_size=22][b]" + _bb(nombre) + "[/b][/font_size]\nVos"
		if region != "":
			cuerpo += "\n" + _bb(region)
		_mapa_carta.custom_minimum_size = Vector2(0, 96)
		_mapa_carta.append_text(cuerpo)
		_mapa_lienzo.resumen = nombre
		_mapa_lienzo.detalle = "Vos"
		_mapa_lienzo.queue_redraw()
		return
	if indice < 0 or indice >= _mapa_puntos.size():
		return
	var punto: Dictionary = _mapa_puntos[indice]
	var nombre := str(punto.get("nombre", ""))
	var region := str(punto.get("region", ""))
	var tipo := str(punto.get("tipo", ""))
	_mapa_carta.clear()
	var cuerpo := "[font_size=22][b]" + _bb(nombre) + "[/b][/font_size]\n"
	if tipo != "":
		cuerpo += _bb(tipo) + "\n"
	if region != "":
		cuerpo += _bb(region) + "\n"
	var km := _km(_mapa_lienzo.aqui, punto)
	if km >= 0.0:
		cuerpo += "A %s km de vos." % _km_texto(km)
	_mapa_carta.custom_minimum_size = Vector2(0, 120)
	_mapa_carta.append_text(cuerpo)
	_mapa_lienzo.resumen = nombre
	_mapa_lienzo.detalle = region
	_mapa_lienzo.queue_redraw()

func _al_tarjeta(indice: int) -> void:
	if indice < 0 or indice >= _mapa_puntos.size():
		return
	var punto: Dictionary = _mapa_puntos[indice]
	if punto.get("lat") == null:
		_aviso("Ubicando…", false)
		_mapa_lienzo.ocupado = true
		_mapa_gen += 1
		var gen := _mapa_gen
		var hilo := Thread.new()
		_mapa_hilos.append(hilo)
		hilo.start(_situar_en_fondo.bind(str(punto.get("id", "")), gen, hilo))
		return
	_mapa_lienzo.ir_a(indice)

func _situar_en_fondo(id: String, gen: int, hilo: Thread) -> void:
	var respuesta := _nucleo(PackedStringArray(["espacio", "situar", "--id", id]))
	call_deferred("_aplicar_ubicar", gen, respuesta, "Quedó en el mapa.", hilo)

func _buscar_clima() -> void:
	_pedir_clima(_mapa_buscar.text.strip_edges())

func _dejar_lugar() -> void:
	var nombre := _mapa_buscar.text.strip_edges()
	if nombre == "":
		_aviso("Escribí el lugar.", true)
		return
	_aviso("Dejando el lugar…", false)
	_mapa_lienzo.ocupado = true
	_lanzar_ubicar(nombre, "", "Quedó en el mapa.")

func _marcar_aca() -> void:
	var nombre := _mapa_buscar.text.strip_edges()
	if nombre == "":
		nombre = str(_mapa_lienzo.aqui.get("nombre", ""))
	if nombre == "":
		_aviso("Escribí dónde estás.", true)
		return
	_aviso("Marcando Acá…", false)
	_mapa_lienzo.ocupado = true
	_lanzar_ubicar(nombre, "aca", "A partir de ahora este es Acá.")

func _lanzar_ubicar(nombre: String, tipo: String, listo: String) -> void:
	_mapa_gen += 1
	var gen := _mapa_gen
	var hilo := Thread.new()
	_mapa_hilos.append(hilo)
	hilo.start(_ubicar_en_fondo.bind(nombre, tipo, listo, gen, hilo))

func _ubicar_en_fondo(nombre: String, tipo: String, listo: String, gen: int, hilo: Thread) -> void:
	var args: PackedStringArray = ["espacio", "ubicar", "--titulo", nombre]
	if tipo != "":
		args.append("--tipo")
		args.append(tipo)
	var respuesta := _nucleo(args)
	call_deferred("_aplicar_ubicar", gen, respuesta, listo, hilo)

func _aplicar_ubicar(gen: int, respuesta: Dictionary, listo: String, hilo: Thread) -> void:
	_cerrar_hilo(hilo)
	if gen != _mapa_gen:
		return
	_mapa_lienzo.ocupado = false
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No pude dejar el lugar.")), true)
		return
	_mapa_buscar.text = ""
	_aviso(listo, false)
	_pedir_mapa(_organo if _organo == "mapamundi" else "mapa")

func _km(a: Dictionary, b: Dictionary) -> float:
	if a.get("lat") == null or b.get("lat") == null:
		return -1.0
	var lat1 := deg_to_rad(float(a["lat"]))
	var lat2 := deg_to_rad(float(b["lat"]))
	var dlat := lat2 - lat1
	var dlon := deg_to_rad(float(b["lon"]) - float(a["lon"]))
	var h := sin(dlat / 2.0) * sin(dlat / 2.0) + cos(lat1) * cos(lat2) * sin(dlon / 2.0) * sin(dlon / 2.0)
	return 6371.0 * 2.0 * asin(sqrt(h))

func _km_texto(km: float) -> String:
	if km < 10.0:
		return "%.1f" % km
	return str(int(round(km)))

func _entero(v) -> String:
	if typeof(v) != TYPE_FLOAT and typeof(v) != TYPE_INT:
		return "—"
	return str(int(round(float(v))))

func _bb(texto: String) -> String:
	return texto.replace("[", "(").replace("]", ")")

func _notification(what: int) -> void:
	if what == NOTIFICATION_RESIZED:
		_al_redimensionar()
	elif what == NOTIFICATION_WM_CLOSE_REQUEST or what == NOTIFICATION_PREDELETE:
		_soltar_hilos_mapa()

func _exit_tree() -> void:
	_soltar_hilos_mapa()

func _al_redimensionar() -> void:
	if _margen == null:
		return
	var angosto := size.x < 640
	var m := 12 if angosto else 24
	if _margen.get_theme_constant("margin_left") != m:
		for lado in ["margin_left", "margin_right", "margin_top", "margin_bottom"]:
			_margen.add_theme_constant_override(lado, m)
	if _mapa_lienzo == null or _mapa_scroll == null or not _mapa_scroll.visible:
		return
	_mapa_lienzo.angosto = angosto or size.y > size.x
	var fraccion := 0.78 if _organo == "mapamundi" else 0.52
	var alto: float = max(360.0, min(size.y * fraccion, 760.0))
	_mapa_lienzo.custom_minimum_size = Vector2(0, alto)
	_mapa_lienzo.queue_redraw()

func _armar_cajon() -> void:
	_cajon = Control.new()
	_cajon.set_anchors_preset(Control.PRESET_FULL_RECT)
	_cajon.visible = false
	_cajon.mouse_filter = Control.MOUSE_FILTER_STOP
	add_child(_cajon)
	var dimmer := ColorRect.new()
	dimmer.color = Color(0, 0, 0, 0.55)
	dimmer.set_anchors_preset(Control.PRESET_FULL_RECT)
	dimmer.gui_input.connect(_clic_dimmer)
	_cajon.add_child(dimmer)
	_cajon_panel = Panel.new()
	_cajon_panel.set_anchors_preset(Control.PRESET_FULL_RECT)
	_cajon_panel.offset_left = 36
	_cajon_panel.offset_top = 24
	_cajon_panel.offset_right = -36
	_cajon_panel.offset_bottom = -72
	var estilo := StyleBoxFlat.new()
	estilo.bg_color = Color("121316")
	estilo.border_color = Color("c4a062")
	estilo.set_border_width_all(1)
	_cajon_panel.add_theme_stylebox_override("panel", estilo)
	_cajon.add_child(_cajon_panel)
	var barra := HBoxContainer.new()
	barra.set_anchors_preset(Control.PRESET_TOP_WIDE)
	barra.offset_left = 16
	barra.offset_top = 8
	barra.offset_right = -16
	barra.offset_bottom = 44
	barra.add_theme_constant_override("separation", 16)
	_cajon_panel.add_child(barra)
	_modal_titulo = Label.new()
	_modal_titulo.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_modal_titulo.add_theme_font_size_override("font_size", 20)
	_modal_titulo.add_theme_color_override("font_color", Color("e6e6e8"))
	barra.add_child(_modal_titulo)
	var minimizar := _marca_chica("minimizar")
	minimizar.gui_input.connect(func(event: InputEvent):
		if _es_clic(event):
			_minimizar_modal()
	)
	barra.add_child(minimizar)
	var cerrar := _marca_chica("cerrar")
	cerrar.gui_input.connect(func(event: InputEvent):
		if _es_clic(event):
			_cerrar_modal()
	)
	barra.add_child(cerrar)
	_modal_cuerpo = Control.new()
	_modal_cuerpo.set_anchors_preset(Control.PRESET_FULL_RECT)
	_modal_cuerpo.offset_top = 48
	_modal_cuerpo.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_cajon_panel.add_child(_modal_cuerpo)
	_banda = HBoxContainer.new()
	_banda.set_anchors_preset(Control.PRESET_BOTTOM_WIDE)
	_banda.offset_left = 28
	_banda.offset_top = -60
	_banda.offset_right = -28
	_banda.offset_bottom = -12
	_banda.add_theme_constant_override("separation", 8)
	_banda.visible = false
	_banda.z_index = 30
	add_child(_banda)

func _cerrar_cajon() -> void:
	_cerrar_modal()

func _clic_dimmer(event: InputEvent) -> void:
	if _es_clic(event):
		_cerrar_modal()

func _titulo_modal(destino: String) -> String:
	if destino == "hablar":
		return "Hablar"
	if destino == "mesa":
		return "Mesa"
	if destino == "tv":
		return "Tele"
	return _nombre_pagina(destino)

func _abrir_modal(destino: String) -> void:
	if _menu:
		_menu.visible = true
	if _modal_abierto != "" and _modal_abierto != destino and _cajon and _cajon.visible:
		if not _minimizados.has(_modal_abierto):
			_minimizados.append(_modal_abierto)
	_minimizados.erase(destino)
	_modal_abierto = destino
	if _modal_titulo:
		_modal_titulo.text = _titulo_modal(destino)
	if _cajon:
		_cajon.visible = true
	if destino == "hablar":
		if _margen:
			_margen.visible = false
		_guardar_fuera(_mesa_raiz)
		_montar(_chat)
		_chat_estado.text = ""
		if _chat_historial:
			_chat_historial.clear()
			_chat_historial.append_text("[color=#9a9ca4]…[/color]")
		_pedir_nucleo(PackedStringArray(["historial"]), "_historial_chat_listo", {"destino": "hablar"}, "historial_chat")
		_chat_linea.grab_focus()
	elif destino == "mesa":
		if _margen:
			_margen.visible = false
		_guardar_fuera(_chat)
		_montar(_mesa_raiz)
		if not _mesa_cargada or _mesa.is_empty():
			_cargar_mesa()
	else:
		_guardar_fuera(_chat)
		_guardar_fuera(_mesa_raiz)
		if _margen:
			_margen.visible = true
		_mostrar(destino)
	_pintar_banda()
	call_deferred("_fijar_titulo")

func _historial_chat_listo(dato: Dictionary, _meta: Dictionary) -> void:
	if _modal_abierto != "hablar":
		return
	_pintar_chat(dato)

func _montar(nodo: Control) -> void:
	if nodo == null or _modal_cuerpo == null:
		return
	if nodo.get_parent() != _modal_cuerpo:
		nodo.reparent(_modal_cuerpo)
	nodo.set_anchors_preset(Control.PRESET_FULL_RECT)
	nodo.offset_left = 0
	nodo.offset_top = 0
	nodo.offset_right = 0
	nodo.offset_bottom = 0
	nodo.visible = true

func _guardar_fuera(nodo: Control) -> void:
	if nodo == null:
		return
	if nodo.get_parent() != self:
		nodo.reparent(self)
	nodo.visible = false

func _cerrar_modal() -> void:
	_modal_abierto = ""
	if _cajon:
		_cajon.visible = false
	_guardar_fuera(_chat)
	_guardar_fuera(_mesa_raiz)
	if _linea:
		_linea.release_focus()
	if _menu:
		_menu.visible = true

func _minimizar_modal() -> void:
	if _modal_abierto == "":
		return
	if not _minimizados.has(_modal_abierto):
		_minimizados.append(_modal_abierto)
	if _cajon:
		_cajon.visible = false
	if _linea:
		_linea.release_focus()
	_pintar_banda()

func _pintar_banda() -> void:
	if _banda == null:
		return
	for hijo in _banda.get_children():
		_banda.remove_child(hijo)
		hijo.queue_free()
	_banda.visible = not _minimizados.is_empty()
	for destino in _minimizados:
		var chip := _marca_chica(_titulo_modal(str(destino)))
		chip.gui_input.connect(_clic_chip.bind(str(destino)))
		_banda.add_child(chip)

func _clic_chip(event: InputEvent, destino: String) -> void:
	if _es_clic(event):
		_abrir_modal(destino)

func _abrir_dominio(indice: int) -> void:
	if indice < 0 or indice >= DOMINIOS.size():
		return
	var organos: Array = ORGANOS.get(DOMINIOS[indice], [])
	_llenar_cambio(organos)
	if not organos.is_empty():
		_abrir_modal(str(organos[0]))

func _abrir_pagina(cual: String) -> void:
	_llenar_cambio([cual])
	_abrir_modal(cual)

func _llenar_cambio(paginas: Array) -> void:
	if _cajon_cambio == null:
		return
	for hijo in _cajon_cambio.get_children():
		_cajon_cambio.remove_child(hijo)
		hijo.queue_free()
	var volver := _marca_chica("menú")
	volver.gui_input.connect(_clic_volver)
	_cajon_cambio.add_child(volver)
	for pagina in paginas:
		var destino := str(pagina)
		var etiqueta := _marca_chica(_nombre_pagina(destino))
		etiqueta.gui_input.connect(_clic_pagina.bind(destino))
		_cajon_cambio.add_child(etiqueta)

func _clic_volver(event: InputEvent) -> void:
	if _es_clic(event):
		_ir_menu()

func _clic_pagina(event: InputEvent, destino: String) -> void:
	if _es_clic(event):
		_abrir_modal(destino)

func _nombre_pagina(cual: String) -> String:
	var ficha := _ficha_organo(cual)
	if not ficha.is_empty():
		return str(ficha.get("titulo", cual))
	match cual:
		"archivo":
			return "Archivo"
		"vida":
			return "Vida"
		"perfil":
			return "Perfil"
		"mcp":
			return "MCP"
		"hoy":
			return "Hoy"
		"aire":
			return "Aire"
		_:
			return str(_TITULO.get(cual, cual))

func _marca_chica(texto: String) -> Label:
	var etiqueta := Label.new()
	etiqueta.text = texto
	etiqueta.mouse_filter = Control.MOUSE_FILTER_STOP
	etiqueta.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	etiqueta.add_theme_font_size_override("font_size", 14)
	etiqueta.add_theme_color_override("font_color", Color("c4a062"))
	return etiqueta

func _es_clic(event: InputEvent) -> bool:
	return event is InputEventMouseButton and event.pressed and (event as InputEventMouseButton).button_index == MOUSE_BUTTON_LEFT

func _armar_mesa() -> void:
	_mesa_raiz = Control.new()
	_mesa_raiz.set_anchors_preset(Control.PRESET_FULL_RECT)
	_mesa_raiz.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_mesa_raiz)

	var franja := HBoxContainer.new()
	franja.set_anchors_preset(Control.PRESET_TOP_WIDE)
	franja.offset_left = 28
	franja.offset_top = 18
	franja.offset_right = -28
	franja.offset_bottom = 108
	franja.add_theme_constant_override("separation", 18)
	franja.alignment = BoxContainer.ALIGNMENT_CENTER
	_mesa_raiz.add_child(franja)
	var a_menu := _marca_chica("menú")
	a_menu.gui_input.connect(func(event: InputEvent):
		if _es_clic(event):
			_ir_menu()
	)
	franja.add_child(a_menu)

	_trato_lbl = Label.new()
	_trato_lbl.add_theme_font_size_override("font_size", 28)
	_trato_lbl.add_theme_color_override("font_color", Color("e6e6e8"))
	_trato_lbl.custom_minimum_size = Vector2(160, 0)
	_trato_lbl.mouse_filter = Control.MOUSE_FILTER_STOP
	_trato_lbl.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	_trato_lbl.gui_input.connect(func(event: InputEvent):
		if _es_clic(event):
			_abrir_pagina("perfil")
	)
	franja.add_child(_trato_lbl)

	var centro_franja := VBoxContainer.new()
	centro_franja.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	centro_franja.add_theme_constant_override("separation", 4)
	franja.add_child(centro_franja)
	_todo_el_dia = Label.new()
	_todo_el_dia.add_theme_font_size_override("font_size", 12)
	_todo_el_dia.add_theme_color_override("font_color", Color("9a9ca4"))
	_todo_el_dia.mouse_filter = Control.MOUSE_FILTER_IGNORE
	centro_franja.add_child(_todo_el_dia)
	_franja_barra = Control.new()
	_franja_barra.custom_minimum_size = Vector2(240, 36)
	_franja_barra.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	centro_franja.add_child(_franja_barra)
	var base := ColorRect.new()
	base.color = Color("2a2c32")
	base.mouse_filter = Control.MOUSE_FILTER_IGNORE
	base.set_anchors_preset(Control.PRESET_BOTTOM_WIDE)
	base.offset_top = -2
	_franja_barra.add_child(base)
	_capa_bloques = Control.new()
	_capa_bloques.set_anchors_preset(Control.PRESET_FULL_RECT)
	_capa_bloques.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_franja_barra.add_child(_capa_bloques)
	_marca = ColorRect.new()
	_marca.color = Color("c4a062")
	_marca.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_marca.size = Vector2(2, 36)
	_marca.z_index = 2
	_franja_barra.add_child(_marca)
	_marca_hora = Label.new()
	_marca_hora.add_theme_font_size_override("font_size", 11)
	_marca_hora.add_theme_color_override("font_color", Color("c4a062"))
	_marca_hora.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_marca_hora.z_index = 3
	_franja_barra.add_child(_marca_hora)
	_franja_barra.resized.connect(_pintar_bloques)

	_fecha_lbl = Label.new()
	_fecha_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	_fecha_lbl.custom_minimum_size = Vector2(210, 0)
	_fecha_lbl.add_theme_font_size_override("font_size", 14)
	_fecha_lbl.add_theme_color_override("font_color", Color("9a9ca4"))
	_fecha_lbl.mouse_filter = Control.MOUSE_FILTER_IGNORE
	franja.add_child(_fecha_lbl)

	var centro := VBoxContainer.new()
	centro.set_anchors_preset(Control.PRESET_FULL_RECT)
	centro.offset_left = 28
	centro.offset_top = 124
	centro.offset_right = -468
	centro.offset_bottom = -188
	centro.add_theme_constant_override("separation", 16)
	_mesa_raiz.add_child(centro)
	_carta_caja = VBoxContainer.new()
	_carta_caja.size_flags_vertical = Control.SIZE_EXPAND_FILL
	centro.add_child(_carta_caja)
	_mano = HBoxContainer.new()
	_mano.add_theme_constant_override("separation", 12)
	_mano.custom_minimum_size = Vector2(0, 118)
	centro.add_child(_mano)
	_papel_pozo = Control.new()
	_papel_pozo.custom_minimum_size = Vector2(0, 96)
	_papel_pozo.mouse_filter = Control.MOUSE_FILTER_STOP
	_papel_pozo.gui_input.connect(_clic_pozo.bind("papel"))
	centro.add_child(_papel_pozo)
	var encargos := Label.new()
	encargos.text = "encargos"
	encargos.mouse_filter = Control.MOUSE_FILTER_IGNORE
	encargos.add_theme_font_size_override("font_size", 14)
	encargos.add_theme_color_override("font_color", Color("9a9ca4"))
	encargos.position = Vector2(0, 0)
	_papel_pozo.add_child(encargos)
	_papeles_caja = HBoxContainer.new()
	_papeles_caja.position = Vector2(0, 18)
	_papeles_caja.add_theme_constant_override("separation", 10)
	_papeles_caja.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_papel_pozo.add_child(_papeles_caja)

	var derecha := Control.new()
	derecha.set_anchors_preset(Control.PRESET_RIGHT_WIDE)
	derecha.offset_left = -440
	derecha.offset_right = -24
	derecha.offset_top = 124
	derecha.offset_bottom = -188
	derecha.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_mesa_raiz.add_child(derecha)
	_liga_pozo = Control.new()
	_liga_pozo.set_anchors_preset(Control.PRESET_FULL_RECT)
	_liga_pozo.offset_bottom = 0
	_liga_pozo.mouse_filter = Control.MOUSE_FILTER_STOP
	_liga_pozo.gui_input.connect(_clic_pozo.bind("forjar"))
	derecha.add_child(_liga_pozo)
	var liga_leyenda := Label.new()
	liga_leyenda.text = "liga"
	liga_leyenda.mouse_filter = Control.MOUSE_FILTER_IGNORE
	liga_leyenda.add_theme_font_size_override("font_size", 14)
	liga_leyenda.add_theme_color_override("font_color", Color("9a9ca4"))
	_liga_pozo.add_child(liga_leyenda)
	var columna_liga := VBoxContainer.new()
	columna_liga.set_anchors_preset(Control.PRESET_FULL_RECT)
	columna_liga.offset_top = 16
	columna_liga.mouse_filter = Control.MOUSE_FILTER_IGNORE
	columna_liga.add_theme_constant_override("separation", 8)
	_liga_pozo.add_child(columna_liga)
	_fichas_caja = VBoxContainer.new()
	_fichas_caja.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_fichas_caja.add_theme_constant_override("separation", 6)
	columna_liga.add_child(_fichas_caja)
	_lapidas_caja = VBoxContainer.new()
	_lapidas_caja.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_lapidas_caja.add_theme_constant_override("separation", 2)
	columna_liga.add_child(_lapidas_caja)

	var dominios := HBoxContainer.new()
	dominios.set_anchors_preset(Control.PRESET_BOTTOM_WIDE)
	dominios.offset_left = 28
	dominios.offset_top = -176
	dominios.offset_right = -28
	dominios.offset_bottom = -108
	dominios.add_theme_constant_override("separation", 8)
	_mesa_raiz.add_child(dominios)
	for indice in DOMINIOS.size():
		var placa := PanelContainer.new()
		placa.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		placa.custom_minimum_size = Vector2(0, 56)
		placa.mouse_filter = Control.MOUSE_FILTER_STOP
		placa.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
		placa.gui_input.connect(_clic_celda.bind(indice))
		var nombre := Label.new()
		nombre.text = DOMINIOS[indice]
		nombre.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		nombre.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		nombre.mouse_filter = Control.MOUSE_FILTER_IGNORE
		nombre.add_theme_font_size_override("font_size", 15)
		placa.add_child(nombre)
		dominios.add_child(placa)
		_placas.append(placa)
	var mcp := _marca_chica("MCP")
	mcp.custom_minimum_size = Vector2(72, 0)
	mcp.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	mcp.gui_input.connect(func(event: InputEvent):
		if _es_clic(event):
			_abrir_pagina("mcp")
	)
	dominios.add_child(mcp)
	var placa_tv := PanelContainer.new()
	placa_tv.custom_minimum_size = Vector2(156, 56)
	placa_tv.mouse_filter = Control.MOUSE_FILTER_STOP
	placa_tv.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	placa_tv.gui_input.connect(func(event: InputEvent):
		if _es_clic(event):
			_abrir_menu_tv()
	)
	_tv_marca = Label.new()
	_tv_marca.text = "Conectar TV"
	_tv_marca.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_tv_marca.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	_tv_marca.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_tv_marca.add_theme_font_size_override("font_size", 15)
	_tv_marca.add_theme_color_override("font_color", Color("c4a062"))
	placa_tv.add_child(_tv_marca)
	dominios.add_child(placa_tv)

	_tv_menu = PanelContainer.new()
	_tv_menu.visible = false
	_tv_menu.z_index = 8
	_tv_menu.mouse_filter = Control.MOUSE_FILTER_STOP
	_tv_menu.set_anchors_preset(Control.PRESET_BOTTOM_RIGHT)
	_tv_menu.offset_left = -340
	_tv_menu.offset_right = -24
	_tv_menu.offset_top = -248
	_tv_menu.offset_bottom = -164
	_tv_menu.add_theme_stylebox_override("panel", _caja(Color("14161a"), Color("c4a062")))
	_mesa_raiz.add_child(_tv_menu)
	_tv_menu_caja = VBoxContainer.new()
	_tv_menu_caja.add_theme_constant_override("separation", 10)
	_tv_menu.add_child(_tv_menu_caja)
	_tv_dialogo = FileDialog.new()
	_tv_dialogo.file_mode = FileDialog.FILE_MODE_OPEN_FILE
	_tv_dialogo.access = FileDialog.ACCESS_FILESYSTEM
	_tv_dialogo.filters = PackedStringArray(["*.mp4,*.mkv,*.webm,*.mov,*.avi ; Video"])
	_tv_dialogo.title = "Video para la tele"
	_tv_dialogo.file_selected.connect(_video_tv_elegido)
	add_child(_tv_dialogo)

	var voz_caja := VBoxContainer.new()
	voz_caja.set_anchors_preset(Control.PRESET_BOTTOM_WIDE)
	voz_caja.offset_left = 28
	voz_caja.offset_top = -100
	voz_caja.offset_right = -28
	voz_caja.offset_bottom = -16
	voz_caja.add_theme_constant_override("separation", 2)
	_mesa_raiz.add_child(voz_caja)
	_voz = Label.new()
	_voz.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_voz.clip_text = false
	_voz.custom_minimum_size = Vector2(0, 44)
	_voz.add_theme_font_size_override("font_size", 20)
	_voz.add_theme_color_override("font_color", Color("c4a062"))
	_voz.mouse_filter = Control.MOUSE_FILTER_IGNORE
	voz_caja.add_child(_voz)
	var fila_linea := HBoxContainer.new()
	fila_linea.add_theme_constant_override("separation", 10)
	voz_caja.add_child(fila_linea)
	_modo_lbl = Label.new()
	_modo_lbl.custom_minimum_size = Vector2(64, 0)
	_modo_lbl.add_theme_font_size_override("font_size", 13)
	_modo_lbl.add_theme_color_override("font_color", Color("c4a062"))
	fila_linea.add_child(_modo_lbl)
	_linea = LineEdit.new()
	_linea.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_linea.add_theme_font_size_override("font_size", 18)
	_linea.add_theme_color_override("font_color", Color("e6e6e8"))
	_linea.placeholder_text = "A Mastropiero"
	_linea.add_theme_color_override("font_placeholder_color", Color("9a9ca4"))
	_linea.add_theme_color_override("caret_color", Color("c4a062"))
	var vacio := StyleBoxEmpty.new()
	_linea.add_theme_stylebox_override("normal", vacio)
	_linea.add_theme_stylebox_override("focus", vacio)
	_linea.text_submitted.connect(func(_t): _al_enter())
	fila_linea.add_child(_linea)

func _cargar_mesa() -> void:
	_pedir_nucleo(PackedStringArray(["mesa"]), "_mesa_lista", {}, "mesa")

func _mesa_lista(dato: Dictionary, _meta: Dictionary) -> void:
	if not bool(dato.get("ok", false)):
		_aviso(str(dato.get("error", "No pude abrir la mesa.")), true)
		return
	_mesa = dato
	_mesa_cargada = true
	_pintar_mesa()

func _pintar_mesa() -> void:
	if _trato_lbl == null:
		return
	_trato_lbl.text = str(_mesa.get("trato", ""))
	_fecha_lbl.text = str(_mesa.get("titulo", ""))
	_poner_linea(str(_mesa.get("linea", "")), false)
	_pintar_bloques()
	_pintar_principal()
	_pintar_mano()
	_pintar_papeles()
	_pintar_fichas()
	_pintar_matriz()

func _pintar_bloques() -> void:
	if _capa_bloques == null:
		return
	for hijo in _capa_bloques.get_children():
		_capa_bloques.remove_child(hijo)
		hijo.queue_free()
	var ancho := _franja_barra.size.x
	if ancho < 20 or _mesa.is_empty():
		return
	var enteros: PackedStringArray = []
	for bloque in _mesa.get("bloques", []):
		if bool(bloque.get("todo_el_dia", false)):
			enteros.append(str(bloque.get("titulo", "")))
			continue
		var inicio := float(bloque.get("inicio", 0))
		var fin := float(bloque.get("fin", inicio + 30.0))
		var x := inicio / 1440.0 * ancho
		var w := maxf(6.0, (fin - inicio) / 1440.0 * ancho)
		var marca := ColorRect.new()
		marca.position = Vector2(x, 16)
		marca.size = Vector2(w, 16)
		marca.color = Color("c4a062")
		marca.mouse_filter = Control.MOUSE_FILTER_IGNORE
		marca.tooltip_text = str(bloque.get("titulo", ""))
		_capa_bloques.add_child(marca)
		if w >= 56:
			var nombre := Label.new()
			nombre.text = str(bloque.get("titulo", ""))
			nombre.position = Vector2(x + 4, 14)
			nombre.size = Vector2(w - 6, 20)
			nombre.clip_text = true
			nombre.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
			nombre.add_theme_font_size_override("font_size", 11)
			nombre.add_theme_color_override("font_color", Color("1a140c"))
			nombre.mouse_filter = Control.MOUSE_FILTER_IGNORE
			_capa_bloques.add_child(nombre)
	for hora_marca in [0, 6, 12, 18]:
		var tic := Label.new()
		tic.text = str(hora_marca)
		tic.position = Vector2(float(hora_marca) / 24.0 * ancho, 0)
		tic.mouse_filter = Control.MOUSE_FILTER_IGNORE
		tic.add_theme_font_size_override("font_size", 11)
		tic.add_theme_color_override("font_color", Color("9a9ca4"))
		_capa_bloques.add_child(tic)
	_todo_el_dia.text = " · ".join(enteros)
	var minuto := float(_mesa.get("minuto", 0))
	var mx := minuto / 1440.0 * ancho
	_marca.position = Vector2(mx - 1, 0)
	_marca.size = Vector2(2, _franja_barra.size.y)
	var hora := int(minuto)
	_marca_hora.text = "%02d:%02d" % [hora / 60, hora % 60]
	_marca_hora.position = Vector2(minf(mx + 6.0, ancho - 48.0), -2)

func _pintar_principal() -> void:
	_vaciar(_carta_caja)
	var principal = _mesa.get("principal", null)
	if typeof(principal) != TYPE_DICTIONARY:
		var carta := PanelContainer.new()
		carta.size_flags_vertical = Control.SIZE_EXPAND_FILL
		carta.custom_minimum_size = Vector2(0, 180)
		carta.add_theme_stylebox_override("panel", _caja(Color("17181c"), Color("c4a062")))
		var interior := VBoxContainer.new()
		interior.mouse_filter = Control.MOUSE_FILTER_IGNORE
		carta.add_child(interior)
		var kicker := Label.new()
		kicker.text = "Lo de hoy"
		kicker.mouse_filter = Control.MOUSE_FILTER_IGNORE
		kicker.add_theme_font_size_override("font_size", 14)
		kicker.add_theme_color_override("font_color", Color("c4a062"))
		interior.add_child(kicker)
		var campo := _campo_mesa("Escribí la principal y Enter")
		campo.text_submitted.connect(_fijar_principal_mesa)
		interior.add_child(campo)
		_carta_caja.add_child(carta)
		return
	_carta_caja.add_child(_hacer_carta(principal, true))

func _pintar_mano() -> void:
	_vaciar(_mano)
	var cartas: Array = []
	var primarias: Array = _mesa.get("primarias", [])
	for i in mini(4, primarias.size()):
		cartas.append(primarias[i])
	for disparada in _mesa.get("disparadas", []):
		if cartas.size() >= 4:
			break
		cartas.append(disparada)
	for carta in cartas:
		_mano.add_child(_hacer_carta(carta, false))
	_mano.visible = not cartas.is_empty()

func _pintar_papeles() -> void:
	_vaciar(_papeles_caja)
	_papeles.clear()
	var n := 0
	for tarea in _mesa.get("tareas", []):
		if str(tarea.get("estado", "")) != "pendiente":
			continue
		if n >= 6:
			break
		var papel := PanelContainer.new()
		papel.custom_minimum_size = Vector2(72, 64)
		papel.add_theme_stylebox_override("panel", _caja(Color("1a1814"), Color("c4a062")))
		papel.mouse_filter = Control.MOUSE_FILTER_STOP
		var sigla := Label.new()
		sigla.text = str(tarea.get("sigla", ""))
		sigla.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		sigla.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		sigla.add_theme_font_size_override("font_size", 14)
		sigla.add_theme_color_override("font_color", Color("c4a062"))
		sigla.mouse_filter = Control.MOUSE_FILTER_IGNORE
		papel.add_child(sigla)
		_papeles_caja.add_child(papel)
		_papeles[str(int(tarea.get("id", 0)))] = papel
		n += 1
	if n == 0:
		var vacio := PanelContainer.new()
		vacio.custom_minimum_size = Vector2(280, 64)
		vacio.add_theme_stylebox_override("panel", _caja(Color("17181c"), Color("c4a062")))
		var campo := _campo_mesa("Dejá un encargo. BUS y la frase, si hace falta")
		campo.text_submitted.connect(func(t: String):
			_modo = "papel"
			_publicar_linea(t)
			_modo = "hablar"
			_marcar_modo()
		)
		vacio.add_child(campo)
		_papeles_caja.add_child(vacio)

func _pintar_fichas() -> void:
	_vaciar(_fichas_caja)
	_vaciar(_lapidas_caja)
	_fichas_nodo.clear()
	var fichas: Array = _mesa.get("fichas", [])
	for i in mini(8, fichas.size()):
		var ficha: Dictionary = fichas[i]
		var pieza := _hacer_ficha(ficha)
		_fichas_caja.add_child(pieza)
		_fichas_nodo[str(ficha.get("id", ""))] = pieza
	if fichas.is_empty():
		var vacio := PanelContainer.new()
		vacio.custom_minimum_size = Vector2(0, 88)
		vacio.add_theme_stylebox_override("panel", _caja(Color("17181c"), Color("c4a062")))
		var interior := VBoxContainer.new()
		interior.mouse_filter = Control.MOUSE_FILTER_IGNORE
		vacio.add_child(interior)
		var kicker := Label.new()
		kicker.text = "Forjar"
		kicker.mouse_filter = Control.MOUSE_FILTER_IGNORE
		kicker.add_theme_font_size_override("font_size", 14)
		kicker.add_theme_color_override("font_color", Color("c4a062"))
		interior.add_child(kicker)
		var campo := _campo_mesa("BUS, EJE, GEN…")
		campo.text_submitted.connect(func(t: String): _forjar_linea(t))
		interior.add_child(campo)
		_fichas_caja.add_child(vacio)
	for lapida in _mesa.get("lapidas", []):
		var piedra := Label.new()
		piedra.text = "%s  %s" % [str(lapida.get("sigla", "")), str(lapida.get("id", ""))]
		piedra.add_theme_font_size_override("font_size", 11)
		piedra.add_theme_color_override("font_color", Color("5c5a56"))
		piedra.mouse_filter = Control.MOUSE_FILTER_IGNORE
		_lapidas_caja.add_child(piedra)

func _pintar_matriz() -> void:
	var vivos: Array = _mesa.get("dominios", [])
	for i in _placas.size():
		var placa: PanelContainer = _placas[i]
		var viva := vivos.has(DOMINIOS[i])
		var tinta := Color("c4a062") if viva else Color("e6e6e8")
		var borde := Color("c4a062") if viva else Color("5c5a56")
		var fondo := Color("1c1914") if viva else Color("17181c")
		placa.add_theme_stylebox_override("panel", _caja(fondo, borde))
		var nombre := placa.get_child(0) as Label
		if nombre:
			nombre.add_theme_color_override("font_color", tinta)

func _campo_mesa(pista: String) -> LineEdit:
	var campo := LineEdit.new()
	campo.placeholder_text = pista
	campo.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	campo.add_theme_font_size_override("font_size", 22)
	campo.add_theme_color_override("font_color", Color("e6e6e8"))
	campo.add_theme_color_override("font_placeholder_color", Color("9a9ca4"))
	campo.add_theme_color_override("caret_color", Color("c4a062"))
	var vacio := StyleBoxEmpty.new()
	campo.add_theme_stylebox_override("normal", vacio)
	campo.add_theme_stylebox_override("focus", vacio)
	return campo

func _fijar_principal_mesa(texto: String) -> void:
	var limpio := texto.strip_edges()
	if limpio == "":
		return
	var respuesta := _nucleo(["mision", "--nivel", "principal", "--texto", limpio])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo fijar la principal.")), true)
		return
	_cargar_mesa()

func _hacer_carta(mision: Dictionary, grande: bool) -> PanelContainer:
	var progreso := int(mision.get("progreso", 0))
	var panel := PanelContainer.new()
	panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	panel.custom_minimum_size = Vector2(160, 168 if grande else 108)
	panel.mouse_filter = Control.MOUSE_FILTER_STOP
	panel.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	panel.add_theme_stylebox_override("panel", _caja(Color("17181c"), Color("c4a062") if grande else Color("6a6a70")))
	var caja := VBoxContainer.new()
	caja.mouse_filter = Control.MOUSE_FILTER_IGNORE
	panel.add_child(caja)
	var nivel := Label.new()
	var cual := str(mision.get("nivel", ""))
	nivel.text = "side" if cual == "terciaria" else cual
	nivel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	nivel.add_theme_font_size_override("font_size", 11)
	nivel.add_theme_color_override("font_color", Color("c4a062") if grande else Color("9a9ca4"))
	caja.add_child(nivel)
	var titulo := Label.new()
	titulo.text = str(mision.get("titulo", ""))
	titulo.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	titulo.size_flags_vertical = Control.SIZE_EXPAND_FILL
	titulo.mouse_filter = Control.MOUSE_FILTER_IGNORE
	titulo.add_theme_font_size_override("font_size", 26 if grande else 15)
	titulo.add_theme_color_override("font_color", Color("e6e6e8"))
	caja.add_child(titulo)
	var riel := Control.new()
	riel.custom_minimum_size = Vector2(0, 4)
	riel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	caja.add_child(riel)
	var barra := ColorRect.new()
	barra.color = Color("c4a062")
	barra.mouse_filter = Control.MOUSE_FILTER_IGNORE
	barra.anchor_left = 0
	barra.anchor_top = 0
	barra.anchor_right = clampf(float(progreso) / 100.0, 0.0, 1.0)
	barra.anchor_bottom = 1
	riel.add_child(barra)
	panel.set_meta("mision", mision)
	panel.gui_input.connect(_clic_carta.bind(panel))
	return panel

func _hacer_ficha(ficha: Dictionary) -> Control:
	var estado := str(ficha.get("estado", ""))
	var fondo := Color("17181c")
	var borde := Color("3a3a3e")
	var tinta := Color("8a8680")
	if estado == "activo":
		fondo = Color("1c1914")
		borde = Color("c4a062")
		tinta = Color("e6e6e8")
	elif estado == "banca":
		fondo = Color("121214")
		borde = Color("5a5348")
		tinta = Color("6e6a60")
	var marco := MarginContainer.new()
	marco.mouse_filter = Control.MOUSE_FILTER_STOP
	if estado == "banca":
		marco.add_theme_constant_override("margin_left", 18)
	var panel := PanelContainer.new()
	panel.custom_minimum_size = Vector2(0, 34 if estado == "banca" else 46)
	panel.add_theme_stylebox_override("panel", _caja(fondo, borde))
	panel.mouse_filter = Control.MOUSE_FILTER_STOP
	marco.add_child(panel)
	var caja := VBoxContainer.new()
	caja.mouse_filter = Control.MOUSE_FILTER_IGNORE
	panel.add_child(caja)
	var fila := HBoxContainer.new()
	fila.mouse_filter = Control.MOUSE_FILTER_IGNORE
	caja.add_child(fila)
	var sigla := Label.new()
	sigla.text = str(ficha.get("sigla", ""))
	sigla.mouse_filter = Control.MOUSE_FILTER_IGNORE
	sigla.add_theme_font_size_override("font_size", 16)
	sigla.add_theme_color_override("font_color", Color("c4a062") if estado == "activo" else tinta)
	fila.add_child(sigla)
	var id := Label.new()
	id.text = "  " + str(ficha.get("id", ""))
	id.mouse_filter = Control.MOUSE_FILTER_IGNORE
	id.add_theme_font_size_override("font_size", 13)
	id.add_theme_color_override("font_color", tinta)
	fila.add_child(id)
	var estado_lbl := Label.new()
	var palabra := "en prueba"
	if estado == "activo":
		palabra = "activa"
	elif estado == "banca":
		palabra = "en la banca"
	estado_lbl.text = "  " + palabra
	estado_lbl.mouse_filter = Control.MOUSE_FILTER_IGNORE
	estado_lbl.add_theme_font_size_override("font_size", 13)
	estado_lbl.add_theme_color_override("font_color", tinta)
	fila.add_child(estado_lbl)
	var xp := clampf(float(ficha.get("xp", 0)), 0.0, 120.0)
	var marca := ColorRect.new()
	marca.custom_minimum_size = Vector2(xp / 120.0 * 160.0, 2)
	marca.color = Color("c4a062")
	marca.mouse_filter = Control.MOUSE_FILTER_IGNORE
	caja.add_child(marca)
	return marco

func _clic_carta(event: InputEvent, panel: Control) -> void:
	if _es_clic(event):
		_adelantar(panel.get_meta("mision"))

func _clic_celda(event: InputEvent, dominio: int) -> void:
	if _es_clic(event):
		_abrir_dominio(dominio)

func _clic_pozo(event: InputEvent, modo: String) -> void:
	if not _es_clic(event):
		return
	_modo = modo
	_marcar_modo()
	_linea.grab_focus()

func _adelantar(mision: Dictionary) -> void:
	var actual := int(mision.get("progreso", 0))
	var siguiente := mini(100, actual + 25)
	if siguiente == actual:
		return
	var respuesta := _nucleo(["mision", "--id", str(int(mision.get("id", 0))), "--progreso", str(siguiente)])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo adelantar.")), true)
		return
	_cargar_mesa()

func _caja(fondo: Color, borde: Color) -> StyleBoxFlat:
	var estilo := StyleBoxFlat.new()
	estilo.bg_color = fondo
	estilo.border_color = borde
	estilo.set_border_width_all(1)
	estilo.set_corner_radius_all(2)
	estilo.content_margin_left = 12
	estilo.content_margin_right = 12
	estilo.content_margin_top = 8
	estilo.content_margin_bottom = 8
	return estilo

func _vaciar(nodo: Node) -> void:
	if nodo == null:
		return
	for hijo in nodo.get_children():
		nodo.remove_child(hijo)
		hijo.queue_free()

func _poner_linea(texto: String, error: bool) -> void:
	if _voz == null:
		return
	_voz.text = texto
	_voz.add_theme_color_override("font_color", Color("d27272") if error else Color("c4a062"))

func _marcar_modo() -> void:
	match _modo:
		"forjar":
			_modo_lbl.text = "forjar"
			_linea.placeholder_text = "BUS"
		"papel":
			_modo_lbl.text = "papel"
			_linea.placeholder_text = "encargo"
		_:
			_modo_lbl.text = ""
			_linea.placeholder_text = "A Mastropiero"

func _al_enter() -> void:
	var texto := _linea.text.strip_edges()
	if texto == "":
		return
	var modo := _modo
	_linea.text = ""
	_modo = "hablar"
	_marcar_modo()
	if modo == "forjar":
		_forjar_linea(texto)
	elif modo == "papel":
		_publicar_linea(texto)
	else:
		_decir(texto)

func _decir(texto: String) -> void:
	var respuesta := _nucleo(["decir", "--texto", texto])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo enviar.")), true)
		return
	_cargar_mesa()
	if _chat and _chat.visible:
		_pintar_chat(_nucleo(["historial"]))

func _clase_de(token: String) -> String:
	var t := token.strip_edges()
	if t == "":
		return ""
	var alta := t.to_upper()
	if _SIGLA.has(alta):
		return str(_SIGLA[alta])
	var baja := t.to_lower()
	for nombre in _SIGLA.values():
		var clase := str(nombre)
		if clase == baja or (baja.length() >= 3 and clase.begins_with(baja)):
			return clase
	return ""

func _forjar_linea(texto: String) -> void:
	var clase := _clase_de(texto)
	if clase == "":
		_aviso("La sigla no es de la liga.", true)
		return
	var respuesta := _nucleo(["forjar", "--clase", clase])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo forjar.")), true)
		return
	_cargar_mesa()
	_poner_linea("Quedó %s." % str(respuesta.get("id", "")), false)

func _publicar_linea(texto: String) -> void:
	var partes := texto.split(" ", false, 1)
	var clase := "buscador"
	var encargo := texto
	if not partes.is_empty():
		var posible := _clase_de(partes[0])
		if posible != "":
			clase = posible
			encargo = partes[1] if partes.size() > 1 else ""
	var respuesta := _nucleo(["publicar", "--clase", clase, "--texto", encargo])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo dejar el encargo.")), true)
		return
	_cargar_mesa()
	_poner_linea("Quedó el encargo.", false)

func _al_tick() -> void:
	if _animando:
		return
	var antes: Dictionary = _mesa.duplicate(true)
	var pos_papel := {}
	for id in _papeles.keys():
		var papel: Control = _papeles[id]
		if is_instance_valid(papel):
			pos_papel[id] = papel.get_global_rect()
	var pos_ficha := {}
	for id2 in _fichas_nodo.keys():
		var ficha: Control = _fichas_nodo[id2]
		if is_instance_valid(ficha):
			pos_ficha[id2] = ficha.get_global_rect()
	_animando = true
	var respuesta := _nucleo(["tick"])
	_animando = false
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "El tick no corrió.")), true)
		return
	var eventos: Array = respuesta.get("eventos", [])
	_cargar_mesa()
	if eventos.is_empty():
		_poner_linea("Tick sin novedades.", false)
	else:
		_poner_linea(str(eventos[0].get("texto", "Tick.")), false)
	_animar_tick(antes, pos_papel, pos_ficha)

func _animar_tick(antes: Dictionary, pos_papel: Dictionary, pos_ficha: Dictionary) -> void:
	var estado_antes := {}
	for ficha in antes.get("fichas", []):
		estado_antes[str(ficha.get("id", ""))] = str(ficha.get("estado", ""))
	for ficha2 in _mesa.get("fichas", []):
		var id := str(ficha2.get("id", ""))
		var estaba := str(estado_antes.get(id, ""))
		var ahora := str(ficha2.get("estado", ""))
		if estaba == "prueba" and ahora == "activo":
			_encender(id)
		elif estaba != "banca" and ahora == "banca" and estaba != "":
			_sentar(id)
	var asignada := {}
	for tarea in _mesa.get("tareas", []):
		if str(tarea.get("estado", "")) == "asignada":
			asignada[str(int(tarea.get("id", 0)))] = str(tarea.get("asignada_a", ""))
	for tarea2 in antes.get("tareas", []):
		if str(tarea2.get("estado", "")) != "pendiente":
			continue
		var idt := str(int(tarea2.get("id", 0)))
		if not asignada.has(idt) or not pos_papel.has(idt):
			continue
		var rect: Rect2 = pos_papel[idt]
		var agente := str(asignada[idt])
		var destino := rect.position
		if pos_ficha.has(agente):
			destino = (pos_ficha[agente] as Rect2).position
		elif _fichas_nodo.has(agente) and is_instance_valid(_fichas_nodo[agente]):
			destino = _fichas_nodo[agente].get_global_position()
		_volar(rect, destino)
	var siguen := {}
	for ficha3 in _mesa.get("fichas", []):
		siguen[str(ficha3.get("id", ""))] = true
	for ficha4 in antes.get("fichas", []):
		var idf := str(ficha4.get("id", ""))
		if siguen.has(idf) or not pos_ficha.has(idf):
			continue
		_caer(pos_ficha[idf])

func _volar(desde: Rect2, destino: Vector2) -> void:
	var vuelo := ColorRect.new()
	vuelo.color = Color("c4a062")
	vuelo.size = desde.size
	vuelo.global_position = desde.position
	vuelo.mouse_filter = Control.MOUSE_FILTER_IGNORE
	vuelo.z_index = 20
	add_child(vuelo)
	var tween := create_tween()
	tween.tween_property(vuelo, "global_position", destino, 0.45)
	tween.parallel().tween_property(vuelo, "modulate:a", 0.0, 0.45)
	tween.tween_callback(vuelo.queue_free)

func _encender(id: String) -> void:
	if not _fichas_nodo.has(id) or not is_instance_valid(_fichas_nodo[id]):
		return
	var nodo: CanvasItem = _fichas_nodo[id]
	nodo.modulate = Color(1.7, 1.45, 0.9)
	var tween := create_tween()
	tween.tween_property(nodo, "modulate", Color.WHITE, 0.45)

func _sentar(id: String) -> void:
	if not _fichas_nodo.has(id) or not is_instance_valid(_fichas_nodo[id]):
		return
	var nodo: CanvasItem = _fichas_nodo[id]
	nodo.modulate = Color(0.55, 0.5, 0.42)
	var tween := create_tween()
	tween.tween_property(nodo, "modulate", Color.WHITE, 0.45)

func _caer(desde: Rect2) -> void:
	var piedra := ColorRect.new()
	piedra.color = Color("3a3a3e")
	piedra.size = Vector2(desde.size.x, 16)
	piedra.global_position = desde.position
	piedra.mouse_filter = Control.MOUSE_FILTER_IGNORE
	piedra.z_index = 20
	add_child(piedra)
	var tween := create_tween()
	tween.tween_property(piedra, "global_position:y", desde.position.y + 40.0, 0.4)
	tween.parallel().tween_property(piedra, "modulate:a", 0.0, 0.4)
	tween.tween_callback(piedra.queue_free)

func _armar_menu() -> void:
	_menu = Control.new()
	_menu.set_anchors_preset(Control.PRESET_FULL_RECT)
	_menu.mouse_filter = Control.MOUSE_FILTER_STOP
	_menu.clip_contents = true
	add_child(_menu)
	_menu_caja = VBoxContainer.new()
	_menu_caja.set_anchors_preset(Control.PRESET_FULL_RECT)
	_menu_caja.offset_left = 28
	_menu_caja.offset_top = 16
	_menu_caja.offset_right = -28
	_menu_caja.offset_bottom = -16
	_menu_caja.add_theme_constant_override("separation", 8)
	_menu.add_child(_menu_caja)
	_menu.resized.connect(func():
		if _menu.visible and not _pintando_menu:
			_pintar_menu("")
	)
	_dialogo_vincular = FileDialog.new()
	_dialogo_vincular.file_mode = FileDialog.FILE_MODE_OPEN_ANY
	_dialogo_vincular.access = FileDialog.ACCESS_FILESYSTEM
	_dialogo_vincular.title = "Vincular carpeta o archivo"
	_dialogo_vincular.file_selected.connect(_vinculo_elegido)
	_dialogo_vincular.dir_selected.connect(_vinculo_elegido)
	add_child(_dialogo_vincular)
	_pintar_menu("")

func _pintar_menu(cual: String) -> void:
	_menu_donde = ""
	if _menu_caja == null or _pintando_menu:
		return
	_pintando_menu = true
	for hijo in _menu_caja.get_children():
		_menu_caja.remove_child(hijo)
		hijo.queue_free()
	var marca := Label.new()
	marca.text = "DEPROCAST" if cual == "" else _rotulo_menu(cual)
	marca.add_theme_font_size_override("font_size", 13 if cual == "" else 28)
	marca.add_theme_color_override("font_color", Color("c4a062") if cual == "" else Color("e6e6e8"))
	_menu_caja.add_child(marca)
	if cual != "":
		var volver := _marca_chica("menú")
		volver.gui_input.connect(func(event: InputEvent):
			if _es_clic(event):
				_pintar_menu("")
		)
		_menu_caja.add_child(volver)
	var hablar := _placa_menu("Hablar", "hablar", 0, "chat y micro, en directo")
	hablar.size_flags_vertical = Control.SIZE_EXPAND_FILL
	hablar.size_flags_stretch_ratio = 1.4
	_menu_caja.add_child(hablar)
	var columnas := 6
	if _menu.size.x > 0 and _menu.size.x < 1100:
		columnas = 4
	if _menu.size.x > 0 and _menu.size.x < 780:
		columnas = 3
	for clave in ["dia", "vida", "liga", "saber", "mundo", "casa"]:
		var rotulo := Label.new()
		rotulo.text = _rotulo_menu(clave)
		rotulo.add_theme_font_size_override("font_size", 13)
		rotulo.add_theme_color_override("font_color", Color("c4a062"))
		_menu_caja.add_child(rotulo)
		var grilla := GridContainer.new()
		grilla.columns = columnas
		grilla.size_flags_vertical = Control.SIZE_EXPAND_FILL
		grilla.add_theme_constant_override("h_separation", 8)
		grilla.add_theme_constant_override("v_separation", 8)
		_menu_caja.add_child(grilla)
		for par in _ARBOL.get(clave, []):
			var placa := _placa_menu(str(par[0]), str(par[1]), 0, "")
			placa.size_flags_vertical = Control.SIZE_EXPAND_FILL
			grilla.add_child(placa)
	_pintando_menu = false

func _rotulo_menu(cual: String) -> String:
	match cual:
		"dia":
			return "Día"
		"vida":
			return "Vida"
		"liga":
			return "Liga"
		"saber":
			return "Saber"
		"mundo":
			return "Mundo"
		"casa":
			return "Casa"
		_:
			return cual

func _placa_menu(titulo: String, destino: String, alto: float, bajada: String) -> PanelContainer:
	var placa := PanelContainer.new()
	placa.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var clics := _clics_de(destino)
	if alto > 0:
		placa.custom_minimum_size = Vector2(0, alto + minf(float(clics), 14.0) * 10.0)
	else:
		placa.custom_minimum_size = Vector2(0, 0)
		placa.size_flags_vertical = Control.SIZE_EXPAND_FILL
	placa.mouse_filter = Control.MOUSE_FILTER_STOP
	placa.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	placa.set_meta("menu", destino)
	var borde := Color("c4a062") if destino == "hablar" or _nombre_vinculo(destino) != "" else Color("6a6a70")
	placa.add_theme_stylebox_override("panel", _caja(Color("17181c"), borde))
	var caja := VBoxContainer.new()
	caja.mouse_filter = Control.MOUSE_FILTER_IGNORE
	caja.alignment = BoxContainer.ALIGNMENT_CENTER
	placa.add_child(caja)
	var nombre := Label.new()
	nombre.text = titulo
	nombre.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	nombre.mouse_filter = Control.MOUSE_FILTER_IGNORE
	nombre.add_theme_font_size_override("font_size", (32 if destino == "hablar" else 18) + mini(clics, 8))
	nombre.add_theme_color_override("font_color", Color("e6e6e8"))
	caja.add_child(nombre)
	var vinculo := _nombre_vinculo(destino)
	if vinculo != "":
		bajada = vinculo
	if bajada != "":
		var sub := Label.new()
		sub.text = bajada
		sub.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		sub.mouse_filter = Control.MOUSE_FILTER_IGNORE
		sub.add_theme_font_size_override("font_size", 15)
		sub.add_theme_color_override("font_color", Color("c4a062"))
		caja.add_child(sub)
	placa.gui_input.connect(_clic_menu.bind(destino))
	return placa

func _clic_menu(event: InputEvent, destino: String) -> void:
	if not (event is InputEventMouseButton) or not event.pressed:
		return
	var boton := event as InputEventMouseButton
	if boton.button_index == MOUSE_BUTTON_RIGHT:
		_pedir_vinculo(destino)
		return
	if boton.button_index != MOUSE_BUTTON_LEFT:
		return
	_crecer(destino)
	if destino.begins_with("@"):
		_pintar_menu(destino.substr(1))
		return
	_abrir_vinculo(destino)
	_abrir_modal(destino)

func _pieza_menu(destino: String) -> Dictionary:
	var pieza = _menu_estado.get(destino, {})
	return pieza if typeof(pieza) == TYPE_DICTIONARY else {}

func _clics_de(destino: String) -> int:
	return int(_pieza_menu(destino).get("clics", 0))

func _nombre_vinculo(destino: String) -> String:
	var ruta := str(_pieza_menu(destino).get("ruta", ""))
	if ruta == "":
		return ""
	var nombre := ruta.get_file()
	return ruta if nombre == "" else nombre

func _cargar_menu_estado() -> void:
	var dato := _nucleo(["menu"])
	if bool(dato.get("ok", false)) and typeof(dato.get("piezas")) == TYPE_DICTIONARY:
		_menu_estado = dato.get("piezas")

func _crecer(destino: String) -> void:
	# Optimista: el click no espera al núcleo.
	var pieza := _pieza_menu(destino).duplicate()
	pieza["clics"] = int(pieza.get("clics", 0)) + 1
	_menu_estado[destino] = pieza
	_pedir_nucleo(PackedStringArray(["menu", "--texto", destino]), "_crecer_listo", {}, "menu_crecer")

func _crecer_listo(respuesta: Dictionary, _meta: Dictionary) -> void:
	if bool(respuesta.get("ok", false)) and typeof(respuesta.get("piezas")) == TYPE_DICTIONARY:
		_menu_estado = respuesta.get("piezas")

func _pedir_vinculo(destino: String) -> void:
	_vinculo_de = destino
	var ruta := str(_pieza_menu(destino).get("ruta", ""))
	if ruta != "":
		_dialogo_vincular.current_dir = ruta if DirAccess.dir_exists_absolute(ruta) else ruta.get_base_dir()
	_dialogo_vincular.popup_centered_ratio(0.7)

func _vinculo_elegido(ruta: String) -> void:
	_guardar_vinculo(_vinculo_de, ruta)

func _guardar_vinculo(destino: String, ruta: String) -> void:
	if destino == "" or ruta == "":
		return
	var respuesta := _nucleo(["menu", "--texto", destino, "--archivo", ruta])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo vincular.")), true)
		return
	if typeof(respuesta.get("piezas")) == TYPE_DICTIONARY:
		_menu_estado = respuesta.get("piezas")
	if _menu and _menu.visible:
		_pintar_menu(_menu_donde)
	_aviso("Quedó vinculado a %s." % _nombre_vinculo(destino), false)

func _abrir_vinculo(destino: String) -> void:
	var ruta := str(_pieza_menu(destino).get("ruta", ""))
	if ruta == "":
		return
	if OS.shell_open(ruta) != OK:
		_aviso("No pude abrir %s." % ruta, true)

func _soltar_en_menu(archivos: PackedStringArray) -> void:
	if archivos.is_empty() or _menu == null or not _menu.visible:
		return
	var destino := _menu_bajo_mouse()
	if destino == "":
		return
	_guardar_vinculo(destino, archivos[0])

func _menu_bajo_mouse() -> String:
	var nodo = get_viewport().gui_get_hovered_control()
	while nodo:
		if nodo.has_meta("menu"):
			return str(nodo.get_meta("menu"))
		nodo = nodo.get_parent()
	return ""

func _ir(destino: String) -> void:
	if destino == "hablar":
		_ir_chat()
		return
	if destino == "mesa":
		_menu.visible = false
		_chat.visible = false
		_mesa_raiz.visible = true
		return
	_menu.visible = false
	if destino == "tv":
		_mostrar("hoy")
		return
	_abrir_pagina(destino)

func _ir_menu() -> void:
	if _grabando:
		_cortar_micro()
	_cerrar_modal()
	if _menu:
		_menu.visible = true
		_pintar_menu("")

func _armar_chat() -> void:
	_chat = Control.new()
	_chat.set_anchors_preset(Control.PRESET_FULL_RECT)
	_chat.visible = false
	_chat.mouse_filter = Control.MOUSE_FILTER_STOP
	add_child(_chat)
	var columna := VBoxContainer.new()
	columna.set_anchors_preset(Control.PRESET_FULL_RECT)
	columna.offset_left = 28
	columna.offset_top = 20
	columna.offset_right = -28
	columna.offset_bottom = -20
	columna.add_theme_constant_override("separation", 12)
	_chat.add_child(columna)
	var cabeza := HBoxContainer.new()
	cabeza.add_theme_constant_override("separation", 16)
	columna.add_child(cabeza)
	var volver := _marca_chica("menú")
	volver.gui_input.connect(func(event: InputEvent):
		if _es_clic(event):
			_ir_menu()
	)
	cabeza.add_child(volver)
	var titulo := Label.new()
	titulo.text = "Hablar"
	titulo.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	titulo.add_theme_font_size_override("font_size", 28)
	titulo.add_theme_color_override("font_color", Color("e6e6e8"))
	cabeza.add_child(titulo)
	_chat_historial = RichTextLabel.new()
	_chat_historial.bbcode_enabled = true
	_chat_historial.scroll_following = true
	_chat_historial.selection_enabled = true
	_chat_historial.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_chat_historial.add_theme_color_override("default_color", Color("e6e6e8"))
	_chat_historial.add_theme_font_size_override("normal_font_size", 18)
	columna.add_child(_chat_historial)
	_chat_estado = Label.new()
	_chat_estado.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_chat_estado.add_theme_font_size_override("font_size", 14)
	_chat_estado.add_theme_color_override("font_color", Color("c4a062"))
	columna.add_child(_chat_estado)
	var fila := HBoxContainer.new()
	fila.add_theme_constant_override("separation", 12)
	fila.custom_minimum_size = Vector2(0, 64)
	columna.add_child(fila)
	_chat_linea = _campo_mesa("A Mastropiero")
	_chat_linea.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_chat_linea.text_submitted.connect(func(_t): _enviar_chat())
	fila.add_child(_chat_linea)
	var micro := PanelContainer.new()
	micro.custom_minimum_size = Vector2(180, 64)
	micro.mouse_filter = Control.MOUSE_FILTER_STOP
	micro.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	micro.add_theme_stylebox_override("panel", _caja(Color("1c1914"), Color("c4a062")))
	micro.gui_input.connect(func(event: InputEvent):
		if _es_clic(event):
			_toggle_micro()
	)
	_micro = Label.new()
	_micro.text = "Micro"
	_micro.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_micro.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	_micro.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_micro.add_theme_font_size_override("font_size", 20)
	_micro.add_theme_color_override("font_color", Color("c4a062"))
	micro.add_child(_micro)
	fila.add_child(micro)

func _ir_chat() -> void:
	_abrir_modal("hablar")

func _enviar_chat() -> void:
	var texto := _chat_linea.text.strip_edges()
	if texto == "":
		return
	_chat_linea.text = ""
	_chat_estado.text = ""
	_decir(texto)

func _pintar_chat(dato: Dictionary) -> void:
	if _chat_historial == null:
		return
	_chat_historial.clear()
	if not bool(dato.get("ok", false)):
		_chat_historial.append_text(str(dato.get("error", "No pude leer el chat.")))
		return
	var mensajes: Array = dato.get("mensajes", [])
	if mensajes.is_empty():
		_chat_historial.append_text("[color=#9a9ca4]Todavía no hay turnos. Escribí, o apretá Micro.[/color]")
		return
	for m in mensajes:
		var rol := str(m.get("rol", ""))
		var quien := _titulo.text if rol == "operador" else "Mastropiero"
		var color := "#e6e6e8" if rol == "operador" else "#c4a062"
		_chat_historial.append_text("[color=%s][b]%s[/b][/color]\n%s\n\n" % [color, quien, str(m.get("texto", ""))])

func _input_chat(tecla: InputEventKey) -> void:
	if tecla.keycode == KEY_ESCAPE:
		_ir_menu()
		get_viewport().set_input_as_handled()
		return
	if _chat_linea == null:
		return
	var escribiendo := _chat_linea.has_focus()
	if (tecla.keycode == KEY_ENTER or tecla.keycode == KEY_KP_ENTER) and not escribiendo:
		_enviar_chat()
		get_viewport().set_input_as_handled()
		return
	if escribiendo or tecla.ctrl_pressed or tecla.alt_pressed or tecla.meta_pressed:
		return
	if tecla.unicode >= 32:
		_chat_linea.grab_focus()
		_chat_linea.text += char(tecla.unicode)
		_chat_linea.caret_column = _chat_linea.text.length()
		get_viewport().set_input_as_handled()

func _toggle_micro() -> void:
	if _grabando:
		_cortar_micro()
	else:
		_abrir_micro()

func _abrir_micro() -> void:
	if FileAccess.file_exists(_WAV):
		DirAccess.remove_absolute(_WAV)
	_grab_pid = OS.create_process("parecord", PackedStringArray(["--file-format=wav", "--rate=16000", "--channels=1", _WAV]), false)
	if _grab_pid < 0:
		_chat_estado.text = "No pude abrir el micro."
		_chat_estado.add_theme_color_override("font_color", Color("d27272"))
		return
	_grabando = true
	_micro.text = "Escuchando"
	_micro.add_theme_color_override("font_color", Color("e6e6e8"))
	_chat_estado.text = "Hablá. Volvé a apretar Micro para mandarlo."
	_chat_estado.add_theme_color_override("font_color", Color("c4a062"))

func _cortar_micro() -> void:
	var pid := _grab_pid
	_grab_pid = -1
	_grabando = false
	_micro.text = "Micro"
	_micro.add_theme_color_override("font_color", Color("c4a062"))
	if pid >= 0:
		OS.execute("kill", PackedStringArray(["-INT", str(pid)]))
	_chat_estado.text = "…"
	await get_tree().create_timer(0.45).timeout
	if not _chat.visible:
		return
	var dicho := _transcribir_micro()
	if dicho == "":
		_chat_estado.text = "Escuché. Para volver la voz a texto hace falta DEPROCAST_VOZ."
		_chat_estado.add_theme_color_override("font_color", Color("d27272"))
		return
	_chat_estado.text = ""
	_decir(dicho)

func _transcribir_micro() -> String:
	if not FileAccess.file_exists(_WAV):
		return ""
	var cmd := OS.get_environment("DEPROCAST_VOZ").strip_edges()
	if cmd == "":
		for candidato in ["whisper", "whisper-cpp"]:
			var salida_which: Array = []
			if OS.execute("which", PackedStringArray([candidato]), salida_which, true) == 0:
				cmd = candidato
				break
	if cmd == "":
		return ""
	var salida: Array = []
	var codigo := OS.execute(cmd, PackedStringArray([_WAV]), salida, true)
	var texto := ""
	for linea in salida:
		if texto != "":
			texto += "\n"
		texto += str(linea)
	texto = texto.strip_edges()
	if codigo != 0 or texto == "":
		return ""
	return texto

func _input(event: InputEvent) -> void:
	if (_dialogo and _dialogo.visible) or (_dialogo_vincular and _dialogo_vincular.visible):
		return
	if not (event is InputEventKey) or not event.pressed or event.echo:
		return
	var tecla := event as InputEventKey
	if _cajon and _cajon.visible:
		if tecla.keycode == KEY_ESCAPE:
			_cerrar_modal()
			get_viewport().set_input_as_handled()
			return
		if _modal_abierto == "hablar":
			_input_chat(tecla)
		return
	if _menu and _menu.visible:
		return
	if tecla.keycode == KEY_ESCAPE:
		_modo = "hablar"
		_linea.text = ""
		_linea.release_focus()
		_marcar_modo()
		get_viewport().set_input_as_handled()
		return
	if _linea == null:
		return
	var foco := get_viewport().gui_get_focus_owner()
	var escribiendo := foco is LineEdit
	if tecla.keycode == KEY_SPACE and not escribiendo and _linea.text.strip_edges() == "" and _modo == "hablar" and not tecla.ctrl_pressed and not tecla.alt_pressed and not tecla.meta_pressed:
		_al_tick()
		get_viewport().set_input_as_handled()
		return
	if (tecla.keycode == KEY_ENTER or tecla.keycode == KEY_KP_ENTER) and not escribiendo:
		_al_enter()
		get_viewport().set_input_as_handled()
		return
	if escribiendo or tecla.ctrl_pressed or tecla.alt_pressed or tecla.meta_pressed:
		return
	if tecla.unicode >= 32:
		_linea.grab_focus()
		_linea.text += char(tecla.unicode)
		_linea.caret_column = _linea.text.length()
		get_viewport().set_input_as_handled()

func _ruta_nucleo() -> String:
	if _nucleo_bin != "" and FileAccess.file_exists(_nucleo_bin):
		return _nucleo_bin
	var proyecto := ProjectSettings.globalize_path("res://")
	# Preferir release: arranca mucho más rápido que debug.
	for relativo in ["../nucleo/target/release/deprocast", "../nucleo/target/debug/deprocast"]:
		var ruta: String = proyecto.path_join(relativo)
		if FileAccess.file_exists(ruta):
			_nucleo_bin = ruta
			return ruta
	return ""

class Lienzo extends Control:
	signal eligio(indice: int)
	var puntos: Array = []
	var aqui: Dictionary = {}
	var busqueda: Dictionary = {}
	var elegido := -1
	var centro := Vector2(-3.7038, 40.4168)
	var grados := 0.12
	var resumen := ""
	var detalle := ""
	var angosto := false
	var modo := "lugar"
	var ocupado := false
	var movido := false
	var _arrastre := false
	var _movio := false
	const _ESPANA: PackedVector2Array = [
		Vector2(-9.3, 41.9), Vector2(-8.2, 43.7), Vector2(-7.0, 43.6), Vector2(-5.8, 43.5),
		Vector2(-4.0, 43.4), Vector2(-1.8, 43.3), Vector2(1.6, 42.4), Vector2(3.2, 42.4),
		Vector2(3.2, 41.8), Vector2(0.6, 40.6), Vector2(0.15, 39.5), Vector2(-0.3, 38.6),
		Vector2(-0.8, 37.6), Vector2(-1.9, 36.7), Vector2(-4.2, 36.5), Vector2(-5.6, 36.0),
		Vector2(-7.2, 37.1), Vector2(-9.0, 38.2), Vector2(-9.5, 39.4), Vector2(-9.3, 41.9),
	]

	func _ready() -> void:
		mouse_filter = Control.MOUSE_FILTER_STOP
		clip_contents = true

	func cargar(lista: Array, aca: Dictionary) -> void:
		puntos = lista
		aqui = aca
		busqueda = {}
		elegido = -1
		movido = false
		if modo == "mundo":
			ver_mundo()
		else:
			ver_aca()

	func poner_busqueda(punto: Dictionary) -> void:
		busqueda = punto
		if _tiene(punto):
			centro = Vector2(float(punto["lon"]), float(punto["lat"]))
			grados = 0.15
		queue_redraw()

	func ir_a(indice: int) -> void:
		if indice < 0 or indice >= puntos.size():
			return
		var p: Dictionary = puntos[indice]
		if not _tiene(p):
			return
		elegido = indice
		centro = Vector2(float(p["lon"]), float(p["lat"]))
		grados = min(grados, 0.18)
		queue_redraw()
		eligio.emit(indice)

	func acercar() -> void:
		_zoom(0.7, size * 0.5)

	func alejar() -> void:
		_zoom(1.4, size * 0.5)

	func ver_aca() -> void:
		modo = "lugar"
		movido = false
		if _tiene(aqui):
			centro = Vector2(float(aqui["lon"]), float(aqui["lat"]))
		elif _tiene(busqueda):
			centro = Vector2(float(busqueda["lon"]), float(busqueda["lat"]))
		grados = 0.08 if angosto else 0.12
		queue_redraw()

	func ver_mundo() -> void:
		modo = "mundo"
		movido = false
		var coords := _coords(false)
		if coords.is_empty():
			centro = Vector2(-3.6, 40.2)
			grados = 8.0
			queue_redraw()
			return
		_encuadrar(coords, 7.0, 40.0)
		if grados < 7.0:
			grados = 7.0
		queue_redraw()

	func ver_todo() -> void:
		movido = false
		var coords := _coords(modo == "lugar")
		if coords.is_empty():
			if modo == "mundo":
				ver_mundo()
			else:
				ver_aca()
			return
		var tope := 3.0 if modo == "lugar" else 40.0
		var piso := 0.08 if modo == "lugar" else 7.0
		_encuadrar(coords, piso, tope)
		queue_redraw()

	func _coords(cerca: bool) -> Array[Vector2]:
		var coords: Array[Vector2] = []
		var origen := Vector2(float(aqui["lon"]), float(aqui["lat"])) if _tiene(aqui) else centro
		if _tiene(aqui):
			coords.append(origen)
		if _tiene(busqueda):
			var b := Vector2(float(busqueda["lon"]), float(busqueda["lat"]))
			if not cerca or origen.distance_to(b) < 4.0:
				coords.append(b)
		for p in puntos:
			if typeof(p) != TYPE_DICTIONARY or not _tiene(p):
				continue
			var c := Vector2(float(p["lon"]), float(p["lat"]))
			if cerca and origen.distance_to(c) >= 4.0:
				continue
			coords.append(c)
		return coords

	func _encuadrar(coords: Array[Vector2], piso: float, tope: float) -> void:
		if coords.is_empty():
			return
		if coords.size() == 1:
			centro = coords[0]
			grados = piso
			return
		var minx := coords[0].x
		var maxx := coords[0].x
		var miny := coords[0].y
		var maxy := coords[0].y
		for c in coords:
			minx = min(minx, c.x)
			maxx = max(maxx, c.x)
			miny = min(miny, c.y)
			maxy = max(maxy, c.y)
		centro = Vector2((minx + maxx) * 0.5, (miny + maxy) * 0.5)
		var cosl: float = max(cos(deg_to_rad(centro.y)), 0.2)
		var span: float = max(maxy - miny, (maxx - minx) * cosl)
		grados = clampf(span * 1.8, piso, tope)

	func _gui_input(event: InputEvent) -> void:
		if ocupado:
			if event is InputEventMouseButton or event is InputEventMouseMotion or event is InputEventScreenDrag or event is InputEventScreenTouch:
				accept_event()
			return
		if event is InputEventMouseButton:
			var boton := event as InputEventMouseButton
			if boton.button_index == MOUSE_BUTTON_WHEEL_UP and boton.pressed:
				_zoom(0.8, boton.position)
			elif boton.button_index == MOUSE_BUTTON_WHEEL_DOWN and boton.pressed:
				_zoom(1.25, boton.position)
			elif boton.button_index == MOUSE_BUTTON_LEFT:
				if boton.pressed:
					_arrastre = true
					_movio = false
				else:
					_arrastre = false
					if not _movio:
						_tocar(boton.position)
			accept_event()
		elif event is InputEventMouseMotion and _arrastre:
			var mov := event as InputEventMouseMotion
			if mov.relative.length() > 3.0:
				_movio = true
			_pan(mov.relative)
			accept_event()
		elif event is InputEventScreenDrag:
			var dedo := event as InputEventScreenDrag
			_pan(dedo.relative)
			_movio = true
			accept_event()
		elif event is InputEventScreenTouch:
			var toque := event as InputEventScreenTouch
			if toque.pressed:
				_movio = false
			elif not _movio:
				_tocar(toque.position)
			accept_event()
		elif event is InputEventMagnifyGesture:
			var gesto := event as InputEventMagnifyGesture
			_zoom(1.0 / max(gesto.factor, 0.05), gesto.position)
			accept_event()

	func _pan(delta: Vector2) -> void:
		var antes := _lonlat(Vector2.ZERO)
		var despues := _lonlat(delta)
		centro += antes - despues
		movido = true
		_contener()
		queue_redraw()

	func _zoom(factor: float, pos: Vector2) -> void:
		var antes := _lonlat(pos)
		grados = clampf(grados * factor, 0.02, 80.0)
		var despues := _lonlat(pos)
		centro += antes - despues
		movido = true
		_contener()
		queue_redraw()

	func _contener() -> void:
		centro.y = clampf(centro.y, -75.0, 75.0)
		if centro.x > 180.0:
			centro.x -= 360.0
		elif centro.x < -180.0:
			centro.x += 360.0
		if modo != "lugar" or not _tiene(aqui):
			return
		var ax := float(aqui["lon"])
		var ay := float(aqui["lat"])
		centro.x = clampf(centro.x, ax - 1.2, ax + 1.2)
		centro.y = clampf(centro.y, ay - 0.8, ay + 0.8)
		grados = clampf(grados, 0.02, 1.2)

	func _tocar(pos: Vector2) -> void:
		if _tiene(aqui):
			var vos := _px(float(aqui["lon"]), float(aqui["lat"]))
			if vos.distance_to(pos) <= 36.0:
				elegido = -1
				centro = Vector2(float(aqui["lon"]), float(aqui["lat"]))
				queue_redraw()
				eligio.emit(-2)
				return
		var mejor := -1
		var dist := 48.0
		for i in puntos.size():
			var p: Dictionary = puntos[i]
			if not _tiene(p) or _cerca_de_aca(p):
				continue
			var d := _px(float(p["lon"]), float(p["lat"])).distance_to(pos)
			if d < dist:
				dist = d
				mejor = i
		elegido = mejor
		if mejor >= 0:
			var elegido_p: Dictionary = puntos[mejor]
			centro = Vector2(float(elegido_p["lon"]), float(elegido_p["lat"]))
			if modo == "lugar":
				grados = min(grados, 0.2)
		queue_redraw()
		if mejor >= 0:
			eligio.emit(mejor)

	func _draw() -> void:
		if size.x < 8.0 or size.y < 8.0:
			return
		draw_rect(Rect2(Vector2.ZERO, size), Color("10161c"))
		var area := _area()
		draw_rect(area, Color("18242c"))
		if grados >= 2.0:
			_costa()
		_grilla(area)
		_anillos()
		_pines()
		_norte(area)
		_escala(area)
		_tira()

	func _area() -> Rect2:
		var abajo := 84.0 if resumen != "" else 12.0
		return Rect2(10, 10, max(size.x - 20.0, 40.0), max(size.y - abajo - 14.0, 40.0))

	func _px(lon: float, lat: float) -> Vector2:
		var area := _area()
		var cosl: float = max(cos(deg_to_rad(centro.y)), 0.2)
		var alto: float = max(grados, 0.01)
		var ancho: float = alto * (area.size.x / area.size.y) / cosl
		var x: float = area.position.x + (lon - centro.x) / ancho * area.size.x + area.size.x * 0.5
		var y: float = area.position.y + (centro.y - lat) / alto * area.size.y + area.size.y * 0.5
		return Vector2(x, y)

	func _lonlat(pos: Vector2) -> Vector2:
		var area := _area()
		var cosl: float = max(cos(deg_to_rad(centro.y)), 0.2)
		var alto: float = max(grados, 0.01)
		var ancho: float = alto * (area.size.x / area.size.y) / cosl
		var lon: float = centro.x + (pos.x - area.position.x - area.size.x * 0.5) / area.size.x * ancho
		var lat: float = centro.y - (pos.y - area.position.y - area.size.y * 0.5) / area.size.y * alto
		return Vector2(lon, lat)

	func _grilla(area: Rect2) -> void:
		var paso := 0.01
		for candidato in [0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0]:
			if candidato <= grados / 3.2:
				paso = candidato
		var esquina := _lonlat(area.position)
		var otra := _lonlat(area.position + area.size)
		var lat0: float = min(esquina.y, otra.y)
		var lat1: float = max(esquina.y, otra.y)
		var lon0: float = min(esquina.x, otra.x)
		var lon1: float = max(esquina.x, otra.x)
		var lat: float = floor(lat0 / paso) * paso
		var fuente := ThemeDB.fallback_font
		var guardia := 0
		while lat <= lat1 and guardia < 24:
			var a := _px(lon0, lat)
			var b := _px(lon1, lat)
			draw_line(a, b, Color("243640"), 1.0)
			if fuente:
				draw_string(fuente, Vector2(area.position.x + 6, a.y - 4), "%.2f°" % lat, HORIZONTAL_ALIGNMENT_LEFT, -1, 13, Color("8b93a0"))
			lat += paso
			guardia += 1
		var lon: float = floor(lon0 / paso) * paso
		guardia = 0
		var escritas := 0
		while lon <= lon1 and guardia < 24:
			var columna := _px(lon, lat0)
			draw_line(columna, _px(lon, lat1), Color("243640"), 1.0)
			if fuente and escritas < 4:
				draw_string(fuente, Vector2(columna.x + 4, area.end.y - 8), "%.2f°" % lon, HORIZONTAL_ALIGNMENT_LEFT, -1, 13, Color("8b93a0"))
				escritas += 1
			lon += paso
			guardia += 1

	func _costa() -> void:
		var poly := PackedVector2Array()
		for p in _ESPANA:
			poly.append(_px(p.x, p.y))
		if poly.size() < 3:
			return
		draw_colored_polygon(poly, Color("1a3330"))
		draw_polyline(poly, Color("3d8f78"), 2.0, true)
		var fuente := ThemeDB.fallback_font
		if fuente:
			var marca := _px(-3.7, 40.2)
			draw_string(fuente, marca, "España", HORIZONTAL_ALIGNMENT_LEFT, -1, 18, Color("8dcebb"))

	func _anillos() -> void:
		if not _tiene(aqui):
			return
		var origen := _px(float(aqui["lon"]), float(aqui["lat"]))
		var km_por_px: float = (grados * 111.0) / max(_area().size.y, 1.0)
		var fuente := ThemeDB.fallback_font
		for km in [1.0, 2.0, 5.0, 10.0, 25.0, 50.0, 100.0]:
			var radio: float = km / km_por_px
			if radio < 36.0 or radio > min(size.x, size.y) * 0.46:
				continue
			draw_arc(origen, radio, 0, TAU, 72, Color("2f6f62"), 1.4, true)
			if fuente:
				draw_string(fuente, origen + Vector2(8, -radio + 14), "%d km" % int(km), HORIZONTAL_ALIGNMENT_LEFT, -1, 14, Color("8dcebb"))

	func _pines() -> void:
		var puestos: Array[Rect2] = []
		var mostrar := puntos.size() <= 8
		for i in puntos.size():
			var p: Dictionary = puntos[i]
			if not _tiene(p) or _cerca_de_aca(p):
				continue
			var pos := _px(float(p["lon"]), float(p["lat"]))
			var radio := 12.0 if angosto else 9.0
			var color := Color("c4a062") if i == elegido else Color("e8e4dc")
			if i == elegido:
				draw_circle(pos, radio + 8.0, Color(color, 0.28))
			draw_line(pos + Vector2(0, radio * 0.4), pos + Vector2(0, radio + 12.0), color, 2.0)
			draw_circle(pos, radio, color)
			draw_circle(pos, radio * 0.38, Color("10161c"))
			if mostrar or i == elegido:
				_etiqueta(pos + Vector2(radio + 6.0, -8.0), str(p.get("nombre", "")), color, puestos)
		if _tiene(busqueda):
			var pos := _px(float(busqueda["lon"]), float(busqueda["lat"]))
			draw_circle(pos, 16.0, Color("7eb6d6", 0.28))
			draw_circle(pos, 8.0, Color("7eb6d6"))
			_etiqueta(pos + Vector2(14, -8), str(busqueda.get("nombre", "Búsqueda")), Color("7eb6d6"), puestos)
		if _tiene(aqui):
			var pos := _px(float(aqui["lon"]), float(aqui["lat"]))
			draw_circle(pos, 22.0, Color("c4a062", 0.22))
			draw_circle(pos, 8.0, Color("c4a062"))
			draw_circle(pos, 3.2, Color("10161c"))
			_etiqueta(pos + Vector2(14, -10), "Vos", Color("c4a062"), puestos)

	func _etiqueta(donde: Vector2, texto: String, color: Color, puestos: Array[Rect2]) -> void:
		if texto == "":
			return
		var fuente := ThemeDB.fallback_font
		if fuente == null:
			return
		var tam := 16 if angosto else 15
		var ancho := fuente.get_string_size(texto, HORIZONTAL_ALIGNMENT_LEFT, -1, tam).x
		var caja := Rect2(donde, Vector2(ancho + 14.0, 24.0))
		if caja.end.x > size.x - 8.0:
			caja.position.x = max(8.0, size.x - caja.size.x - 8.0)
		for previa in puestos:
			if previa.intersects(caja):
				return
		puestos.append(caja)
		draw_rect(caja, Color("0f1012", 0.92))
		draw_rect(caja, color, false, 1.0)
		draw_string(fuente, caja.position + Vector2(7, 17), texto, HORIZONTAL_ALIGNMENT_LEFT, -1, tam, Color("e6e6e8"))

	func _norte(area: Rect2) -> void:
		var o := area.position + Vector2(area.size.x - 28.0, 28.0)
		draw_line(o + Vector2(0, 14), o + Vector2(0, -12), Color("e6e6e8"), 2.0)
		draw_colored_polygon(PackedVector2Array([o + Vector2(0, -16), o + Vector2(-6, -4), o + Vector2(6, -4)]), Color("c4a062"))
		var fuente := ThemeDB.fallback_font
		if fuente:
			draw_string(fuente, o + Vector2(-5, -20), "N", HORIZONTAL_ALIGNMENT_LEFT, -1, 14, Color("c4a062"))

	func _escala(area: Rect2) -> void:
		var km_por_px: float = (grados * 111.0) / max(area.size.y, 1.0)
		var objetivo: float = 110.0 * km_por_px
		var bonito := 1.0
		for candidato in [1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 200.0, 500.0]:
			if candidato <= objetivo:
				bonito = candidato
		var px: float = bonito / km_por_px
		var origen := area.position + Vector2(12, area.size.y - 16)
		draw_line(origen, origen + Vector2(px, 0), Color("e6e6e8"), 2.0)
		draw_line(origen, origen + Vector2(0, -6), Color("e6e6e8"), 2.0)
		draw_line(origen + Vector2(px, 0), origen + Vector2(px, -6), Color("e6e6e8"), 2.0)
		var fuente := ThemeDB.fallback_font
		if fuente:
			draw_string(fuente, origen + Vector2(0, -10), "%d km" % int(bonito), HORIZONTAL_ALIGNMENT_LEFT, -1, 14, Color("e6e6e8"))

	func _tira() -> void:
		if resumen == "":
			return
		var alto := 72.0 if detalle != "" else 44.0
		var caja := Rect2(8, size.y - alto - 8, size.x - 16, alto)
		draw_rect(caja, Color("0f1012", 0.92))
		draw_rect(caja, Color("c4a062"), false, 1.0)
		var fuente := ThemeDB.fallback_font
		if fuente == null:
			return
		var tam := 20 if not angosto else 18
		draw_string(fuente, caja.position + Vector2(12, 26), resumen, HORIZONTAL_ALIGNMENT_LEFT, caja.size.x - 24, tam, Color("e6e6e8"))
		if detalle != "":
			draw_string(fuente, caja.position + Vector2(12, 50), detalle, HORIZONTAL_ALIGNMENT_LEFT, caja.size.x - 24, 16, Color("c4a062"))

	func _tiene(p: Dictionary) -> bool:
		return p.has("lat") and p.get("lat") != null and p.has("lon") and p.get("lon") != null

	func _cerca_de_aca(p: Dictionary) -> bool:
		if not _tiene(aqui) or not _tiene(p):
			return false
		var dlat := float(p["lat"]) - float(aqui["lat"])
		var dlon := float(p["lon"]) - float(aqui["lon"])
		return dlat * dlat + dlon * dlon < 0.000004

class Espectro extends Control:
	var marcas: Array = []

	func _ready() -> void:
		mouse_filter = Control.MOUSE_FILTER_IGNORE
		resized.connect(queue_redraw)

	func poner(datos: Array) -> void:
		marcas = datos
		var n := maxi(_grupos().size(), 1)
		custom_minimum_size = Vector2(0, n * 64)
		queue_redraw()

	func _draw() -> void:
		var w := size.x
		if w < 8:
			return
		var fuente := ThemeDB.fallback_font
		var y := 0.0
		for grupo in _grupos():
			var lo := float(grupo[0]["desde"])
			var hi := lo
			for p in grupo:
				lo = minf(lo, float(p["desde"]))
				hi = maxf(hi, float(p["hasta"]))
			var etiqueta := _hz(lo) + " – " + _hz(hi)
			if hi <= lo * 1.001:
				lo *= 0.998
				hi *= 1.002
			else:
				var margen := (hi - lo) * 0.08
				lo -= margen
				hi += margen
			if fuente:
				draw_string(fuente, Vector2(0, y + 16), etiqueta, HORIZONTAL_ALIGNMENT_LEFT, w, 13, Color("9a9ca4"))
			draw_rect(Rect2(0, y + 22, w, 28), Color("1c1e22"))
			for capa in ["banda", "ocupante", "frecuencia"]:
				for p in grupo:
					var marca: Dictionary = p["marca"]
					if str(marca.get("tipo", "")) != capa:
						continue
					var x0 := (float(p["desde"]) - lo) / (hi - lo) * w
					var x1 := (float(p["hasta"]) - lo) / (hi - lo) * w
					x0 = clampf(x0, 0, w)
					x1 = clampf(maxf(x1, x0 + 2), 0, w)
					var color := _color(marca)
					if capa == "frecuencia":
						draw_line(Vector2(x0, y + 22), Vector2(x0, y + 50), color, 2)
						if fuente:
							draw_string(fuente, Vector2(minf(x0 + 4, w - 80), y + 40), str(marca.get("nombre", "")), HORIZONTAL_ALIGNMENT_LEFT, 76, 12, color)
					else:
						draw_rect(Rect2(x0, y + 26, maxf(x1 - x0, 2), 20), color)
			y += 64

	func _grupos() -> Array:
		var puntos: Array = []
		for marca in marcas:
			if typeof(marca) != TYPE_DICTIONARY:
				continue
			var desde := float(marca.get("desde", marca.get("hz", 0)))
			var hasta := float(marca.get("hasta", desde))
			if desde <= 0:
				continue
			puntos.append({"desde": desde, "hasta": maxf(desde, hasta), "marca": marca})
		puntos.sort_custom(func(a, b): return float(a["desde"]) < float(b["desde"]))
		var grupos: Array = []
		var actual: Array = []
		var tope := 0.0
		for p in puntos:
			if actual.is_empty() or float(p["desde"]) <= tope * 2.0:
				actual.append(p)
				tope = maxf(tope, float(p["hasta"]))
			else:
				grupos.append(actual)
				actual = [p]
				tope = float(p["hasta"])
		if not actual.is_empty():
			grupos.append(actual)
		return grupos

	func _color(marca: Dictionary) -> Color:
		var tipo := str(marca.get("tipo", ""))
		if tipo == "banda":
			if str(marca.get("uso", "")) == "escucha":
				return Color("243044")
			return Color("4a3b24")
		if tipo == "ocupante":
			var estado := str(marca.get("estado", ""))
			if estado == "callado":
				return Color("6b5428")
			if estado == "enlazado":
				return Color("2f5a40")
			if str(marca.get("nombre", "")).begins_with("wifi"):
				return Color("2c4a6b")
			return Color("243830")
		var sentido := str(marca.get("sentido", ""))
		if sentido == "emision":
			return Color("c4a062")
		if sentido == "recepcion":
			return Color("8eadd4")
		return Color("e6e6e8")

	func _hz(hz: float) -> String:
		if hz >= 1000000000.0:
			return _recorte(hz / 1000000000.0) + " GHz"
		if hz >= 1000000.0:
			return _recorte(hz / 1000000.0) + " MHz"
		if hz >= 1000.0:
			return _recorte(hz / 1000.0) + " kHz"
		return str(int(hz)) + " Hz"

	func _recorte(n: float) -> String:
		var s := "%.3f" % n
		while s.ends_with("0"):
			s = s.substr(0, s.length() - 1)
		if s.ends_with("."):
			s = s.substr(0, s.length() - 1)
		return s
