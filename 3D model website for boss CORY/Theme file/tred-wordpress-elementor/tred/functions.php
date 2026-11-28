<?php
/**
 * Tred theme functions
 * Enqueues the ORIGINAL template's CSS/JS unchanged so that every page
 * (whether rendered by a PHP page template or built in Elementor with an
 * HTML widget) looks and behaves exactly like the original HTML template.
 */

if ( ! defined( 'ABSPATH' ) ) exit;

/**
 * Theme support
 */
function tred_theme_setup() {
	add_theme_support( 'title-tag' );
	add_theme_support( 'post-thumbnails' );
	add_theme_support( 'elementor' );          // marks theme as Elementor-friendly
	add_theme_support( 'align-wide' );
}
add_action( 'after_setup_theme', 'tred_theme_setup' );

/**
 * Enqueue original template CSS + JS.
 * Order matches the original HTML <head> and pre-</body> script order exactly.
 */
function tred_enqueue_assets() {

	$dir = get_template_directory_uri();
	$ver = wp_get_theme()->get( 'Version' );

	// Turn off WordPress' bundled jQuery and use the theme's bundled one,
	// since the original JS (uikit, custom.js, contact.js) was built/tested
	// against this exact jQuery version and load order.
	wp_deregister_script( 'jquery' );

	/* ---------- CSS ---------- */
	wp_enqueue_style( 'tred-uikit',        $dir . '/css/uikit.min.css', array(), $ver );
	wp_enqueue_style( 'tred-bootstrap',    $dir . '/css/bootstrap.min.css', array(), $ver );
	wp_enqueue_style( 'tred-font-awesome', $dir . '/css/font-awesome.min.css', array(), $ver );
	wp_enqueue_style( 'tred-style',        $dir . '/css/style.css', array(), $ver );
	wp_enqueue_style( 'tred-responsive',   $dir . '/css/responsive.css', array(), $ver );

	/* ---------- JS (all in footer, same order as original) ---------- */
	wp_enqueue_script( 'jquery',            $dir . '/js/jquery.min.js', array(), $ver, true );
	wp_enqueue_script( 'tred-uikit',        $dir . '/js/uikit.min.js', array( 'jquery' ), $ver, true );
	wp_enqueue_script( 'tred-uikit-icons',  $dir . '/js/uikit-icons.min.js', array( 'tred-uikit' ), $ver, true );
	wp_enqueue_script( 'tred-bootstrap',    $dir . '/js/bootstrap.min.js', array( 'jquery' ), $ver, true );
	wp_enqueue_script( 'tred-modernizr',    $dir . '/js/modernizr.js', array(), $ver, true );
	wp_enqueue_script( 'tred-font-awesome', $dir . '/js/font-awesome.min.js', array(), $ver, true );
	wp_enqueue_script( 'tred-tweenmax',     $dir . '/js/tweenmax.min.js', array(), $ver, true );
	wp_enqueue_script( 'tred-counter',      $dir . '/js/counter.js', array( 'jquery' ), $ver, true );
	wp_enqueue_script( 'tred-contact',      $dir . '/js/contact.js', array( 'jquery' ), $ver, true );
	wp_enqueue_script( 'tred-custom',       $dir . '/js/custom.js', array( 'jquery', 'tred-uikit' ), $ver, true );
}
add_action( 'wp_enqueue_scripts', 'tred_enqueue_assets' );

/**
 * Elementor needs the theme to NOT wrap page content in extra containers
 * on templates that are built entirely in Elementor. The page templates in
 * this theme are already "bare" (no extra wrappers), so no changes needed.
 */

/**
 * Register the site logo / nav menu locations (optional — the header in
 * this theme uses hard-coded links matching the original design, so these
 * are provided only if you want to switch to wp_nav_menu() later).
 */
function tred_register_menus() {
	register_nav_menus( array(
		'primary' => __( 'Primary Menu', 'tred' ),
		'footer'  => __( 'Footer Menu', 'tred' ),
	) );
}
add_action( 'init', 'tred_register_menus' );
