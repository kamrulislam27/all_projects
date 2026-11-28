<!DOCTYPE html>
<html <?php language_attributes(); ?> class="no-js">
<head>
	<meta charset="<?php bloginfo( 'charset' ); ?>">
	<meta name="viewport" content="width=device-width, initial-scale=1.0">

	<!-- Favicon -->
	<link rel="shortcut icon" href="<?php echo get_template_directory_uri(); ?>/favicon.ico">
	<link rel="icon" href="<?php echo get_template_directory_uri(); ?>/favicon.ico" type="image/x-icon">

	<?php wp_head(); ?>
</head>
	<body <?php body_class(); ?>>
	
	
	
		<!-- Cursor -->
		<div class="cursor"></div>
		
		<!-- Cursor Follower-->
        <div class="cursor-follower"></div>
		
		<!-- Scroll to top -->
		<a href="javascript:" id="return-to-top"><p class="text-weight-700 text-large text-blue inter no-margin">Scroll to top. <span class="text-blue" data-uk-icon="icon: arrow-right; ratio: 2"></span></p></a>

		<!-- Search Icon -->
		<a id="search-float" class="uk-navbar-toggle" href="#search-popup" data-uk-toggle><span class="text-blue" data-uk-icon="icon: search; ratio: 1.3"></span></a>



		<!-- Search Modal -->
		<div id="search-popup" class="uk-modal-full uk-modal" data-uk-modal>
		
			<div class="bg-white uk-modal-dialog uk-flex uk-flex-center uk-flex-middle" data-uk-height-viewport>
			
				<button class="bg-black uk-modal-close-full" type="button" data-uk-close></button>
				
				<!-- Input Form -->
				<form class="uk-search width-100 uk-search-large">
				
					<input class="uk-search-input text-capitalize text-weight-400 text-center text-extra-large" type="search" placeholder="Start Typing...">
				
				</form>
				<!-- End Input Form -->
				
			</div>
			
		</div>
		<!-- End Search Modal -->


		<!-- Contact Form Pop Up -->
		<div class="contact-form-popup" data-uk-modal="center: true; esc-close: true; bg-close: true;">
		
			<!-- Modal Container -->
			<div class="uk-modal-dialog padding-70px page-title-medium text-center">
				
				<button class="uk-modal-close-default" type="button" data-uk-close></button>
				
				<!-- Form Container -->
				<form class="contact-form text-left" method="post" action="/wp-content/themes/tred/contact.php">
				
					<!-- Title -->
					<h3 class="uk-modal-title margin-bottom-20px text-weight-600 text-gray-extra-dark line-height-auto">Got a project for us? Tell us everything about it.</h3>
					
					<!-- Sub Title -->
					<p class="text-weight-500 text-blue margin-left-right-auto margin-bottom-20px"><span class="text-blue margin-right-5px" data-uk-icon="icon: info; ratio: 1"></span>Lorem ipsum dolor simet.</p>
					
					<!-- Text Description -->	
					<p class="text-weight-400 text-gray-dark margin-bottom-20px">High-quality parts and lorem ipsum dolor simet algo products using materials like plastics, metals, and ceramics.</p>
					
					
					
					<!-- Messages For The User -->
					<div class="messages"></div>

					<!-- Form Controls -->
					<div class="controls">

						<!-- Row -->
						<div class="row">
						
							<!-- Column -->
							<div class="col-md-12 col-sm-12 col-xs-12">
							
								<!-- Form Group -->
								<div class="form-group">

									<!-- Input -->
									<input class="form-control form_name no-margin-top text-small text-gray-extra-dark text-weight-500 padding-20px" type="text" name="name"  placeholder="First Name *" required="required" data-error="Firstname is required.">

									<!-- Error Block -->
									<div class="help-block with-errors"></div>
								
								</div>
								<!-- End Form Group -->
								
							</div>
							<!-- End Column -->
							
						</div>
						<!-- End Row -->
						
						
						<!-- Row -->
						<div class="row">
							
							<!-- Column -->
							<div class="col-md-12">
							
								<!-- Form Group -->
								<div class="form-group">
								
									<!-- Input -->
									<input class="form-control form_lastname no-margin-top text-small text-gray-extra-dark text-weight-500 padding-20px" type="text" name="surname" placeholder="Last Name *" required="required" data-error="Lastname is required.">
									
									<!-- Error Block -->
									<div class="help-block with-errors"></div>
									
								</div>
								<!-- End Form Group -->
								
							</div>
							<!-- End Column -->

						</div>
						<!-- End Row -->	

						<!-- Row -->
						<div class="row">
						
							<!-- Column -->
							<div class="col-md-6">
							
								<!-- Form Group -->
								<div class="form-group">

									<!-- Input -->
									<input class="form-control form_email no-margin-top text-small text-gray-extra-dark text-weight-500 padding-20px" type="email" name="email" placeholder="E-mail *" required="required" data-error="Valid email is required.">
									
									<!-- Error Block -->
									<div class="help-block with-errors"></div>
								
								</div>
								<!-- End Form Group -->
								
							</div>
							<!-- End Column -->
							
							
						  
							<!-- Column -->
							<div class="col-md-6">
							
								<!-- Form Group -->
								<div class="form-group">

									<!-- Input -->
									<input class="form-control form_phone no-margin-top text-small text-gray-extra-dark text-weight-500 padding-20px" type="tel" name="phone" placeholder="Phone">
									
									<!-- Error Block -->
									<div class="help-block with-errors"></div>
									
								</div>
								<!-- End Form Group -->
								
							</div>
							<!-- End Column -->

						</div>
						<!-- End Row -->	
						

						<!-- Row -->
						<div class="row">
						
							<!-- Column -->
							<div class="col-md-12">
							
								<!-- Form Group -->
								<div class="form-group">
								
									<!-- Input -->
									<textarea class="form-control form_message no-margin-top text-weight-500 text-small text-gray-extra-dark padding-20px" name="message" placeholder="Tell me about your project *" rows="4" required="required" data-error="Please,leave us a message."></textarea>
									
									<!-- Error Block -->
									<div class="help-block with-errors"></div>
									
								</div>
								<!-- End Form Group -->
								
							</div>
							<!-- End Column -->
						  
						  
							<!-- Column -->
							<div class="col-md-12">
							
								<!-- Input -->
								<input type="submit" class="btn-send btn btn-medium btn-blue no-margin-bottom border-radius-10 sm-margin-left-right-auto sm-display-table" value="Send message">
								
							</div>
							<!-- End Column -->
							
						</div>
						<!-- End Row -->
						
					</div>
					<!-- End Form Controls -->
					
				</form>
				<!-- End Form Container -->

			</div>
			<!-- End Modal Container -->
			
		</div>
		<!-- End Contact Form Pop Up -->
		
		
		
		
		<!-- Loading Screen -->
		<div id="loader-wrapper">
			
			<!-- Loading Image -->
			<div class="loader-img"><img src="/wp-content/themes/tred/images/loading-screen.gif" alt="" /></div>
			<!-- END Loading Image -->
			
			
			<!-- Loading Screen Split -->
			<div class="loader-section section-left"></div>
            <div class="loader-section section-right"></div>
			<!-- End Loading Screen Split -->
			
		</div> 
		<!-- End Loading Screen -->
		
		
		<!-- Off-Canvas Navigation -->
		<div id="offcanvas-nav" data-uk-offcanvas="mode: push; overlay: true; esc-close: true;">
		
			<!-- Off-Canvas Bar -->
			<div class="uk-offcanvas-bar bg-white uk-flex uk-flex-middle">
				<div>

					<!-- Off-Canvas Links-->
					<ul class="uk-nav-default uk-nav-parent-icon text-left" data-uk-nav>
					
						
						<li class="margin-top-20px"><a class="uk-navbar-item uk-logo" href="/" data-uk-scroll><img src="/wp-content/themes/tred/images/logo.png" alt="" /></a></li>

						<!-- Link -->
						<li class="margin-bottom-10px">
						
							<a href="/" class="bottom-border border-1px border-color-gray-extra-light"><span class="text-regular text-gray-dark text-weight-400 padding-bottom-20px">Home</span></a>
							
						</li>
						<!-- End Link -->

						<!-- Link -->
						<li class="margin-bottom-10px">
						
							<a href="/services/" class="bottom-border border-1px border-color-gray-extra-light"><span class="text-regular text-gray-dark text-weight-400 padding-bottom-20px">Services</span></a>

						</li>
						<!-- End Link -->
						
						
						<!-- Link -->
						<li class="margin-bottom-10px">
						
							<a href="/gallery/" class="bottom-border border-1px border-color-gray-extra-light"><span class="text-regular text-gray-dark text-weight-400 padding-bottom-20px">Gallery</span></a>
							
						</li>
						<!-- End Link -->
						
						
						<!-- Link -->
						<li class="margin-bottom-10px">
						
							<a href="/pricing/" class="bottom-border border-1px border-color-gray-extra-light"><span class="text-regular text-gray-dark text-weight-400 padding-bottom-20px">Pricing</span></a>
							
						</li>
						<!-- End Link -->
						
						
						<!-- Link -->
						<li class="margin-bottom-10px">
						
							<a href="/testimonials/" class="bottom-border border-1px border-color-gray-extra-light"><span class="text-regular text-gray-dark text-weight-400 padding-bottom-20px">Reviews</span></a>
							
						</li>
						<!-- End Link -->
						
						
						<!-- Link -->
						<li class="margin-bottom-10px">
						
							<a href="#" class="bottom-border border-1px border-color-gray-extra-light"><span class="text-regular text-gray-dark text-weight-400 padding-bottom-20px">Blog</span></a>
							
						</li>
						<!-- End Link -->
						
						
						<!-- Link -->
						<li class="uk-parent margin-bottom-10px">
						
							<a href="#reviews" class="bottom-border border-1px border-color-gray-extra-light"><span class="text-regular text-gray-dark text-weight-400 padding-bottom-20px">Pages</span></a>
							
							<!-- Dropdown -->
							<ul class="uk-nav-sub">

								<li><a href="/services/" class="text-small text-gray-dark">Services</a></li>
								<li><a href="/process/">Process</a></li>
								<li><a href="/gallery/">Gallery</a></li>
								<li><a href="/pricing/">Pricing</a></li>
								
								<li><a href="/testimonials/" class="no-margin no-padding">Testimonials</a></li>
		
							</ul>
							<!-- End Dropdown -->
							
						</li>
						<!-- End Link -->
						
						
						
						<!-- Link -->
						<li class="margin-bottom-10px">
						
							<a href="/#contact" class="bottom-border border-1px border-color-gray-extra-light"><span class="text-regular text-gray-dark text-weight-400 padding-bottom-20px">Contact</span></a>
							
						</li>
						<!-- End Link -->

					</ul>
					<!-- End Off-Canvas Links -->
					
					
					
					<!-- Navigation Footer -->
					<div class="nav-footer margin-top-50px">
				

						<!-- Social Links for Off-Canvas Footer -->
						<ul class="list-unstyled no-margin-bottom margin-top-20px">
						
							<li class="display-inline-block margin-right-25px"><a href="#"><i class="fab fa-facebook facebook"></i></a></li>
							<li class="display-inline-block margin-right-25px"><a href="#"><i class="fab fa-twitter twitter"></i></a></li>
							<li class="display-inline-block margin-right-25px"><a href="#"><i class="fab fa-instagram instagram"></i></a></li>
							<li class="display-inline-block"><a href="#"><i class="fab fa-behance behance"></i></a></li>

						</ul>
						<!-- End Social Links for Off-Canvas Footer -->

						<!-- Copyright Information -->
						<p class="no-margin-bottom margin-top-20px text-largeTred text-weight-400 text-gray-dark text-weight-400">Copyright © 2023 of <a href="https://www.templatemilk.com" target="_blank">templatemilk.</a></p>
						<p class="no-margin-bottom text-largeTred text-weight-400 text-gray-dark text-weight-400 text-black">All rights reserved.</p>
						<!-- End Copyright Information -->
				
					</div>
					<!-- End Navigation Footer -->

				</div>
			</div>
			<!-- End Off-Canvas Bar -->
			
		</div>
		<!-- End Off-Canvas Navigation -->
		

		<!-- Header -->
		<div class="z-index-999">
			
			<!-- Header Options -->
			<div class="navbar-white" data-uk-sticky="animation: uk-animation-slide-top-small; sel-target: .uk-navbar-container; cls-active: uk-navbar-sticky; cls-inactive: uk-navbar-transparent; top: 200">

				<!-- Header Container -->
				<nav class="uk-navbar-container uk-navbar-white" data-uk-navbar="boundary-align: true; align: center;">
				
					<!-- Navigation Left Side -->
					<div class="uk-navbar-left padding-left-four-percent">
					
						<a class="uk-navbar-item uk-logo" href="/" data-uk-scroll=""><img src="/wp-content/themes/tred/images/logo.png" alt=""></a>
					
					</div>
					<!-- End Navigation Left Side -->

					
					<!-- Navigation Right Side -->
					<div class="uk-navbar-right padding-right-four-percent">

						<!-- Links -->
						<ul class="uk-navbar-nav text-weight-600">
							
							<!-- Off-Canvas Navigation Toggle -->
							<li>
							
								<div class="uk-navbar-left uk-hidden@l">
								
									<a class="uk-navbar-toggle" data-uk-navbar-toggle-icon data-uk-toggle="target: #offcanvas-nav"></a>
									
								</div>
							
							</li>
							<!-- End Off-Canvas Navigation Toggle -->
							
							
							<!-- Link -->
							<li>
							
								<a class="text-large uk-visible@l" href="/"><span class="text-gray-dark">Home</span></a>

							</li>
							<!-- End Link -->
		
							<!-- Link -->
							<li>
							
								<a class="text-large uk-visible@l" href="/services/"><span class="text-gray-dark">Services</span></a>

							</li>
							<!-- End Link -->
							
							
							<!-- Link -->
							<li>
							
								<a class="text-large uk-visible@l" href="/gallery/"><span class="text-gray-dark">Gallery</span></a>

							</li>
							<!-- End Link -->
							
							<!-- Link -->
							<li>
							
								<a class="text-large uk-visible@l" href="/pricing/"><span class="text-gray-dark">Pricing</span></a>

							</li>
							<!-- End Link -->
							
							
							
							
							
							<!-- Link -->
							<li>
							
								<a class="text-large uk-visible@l" href="/testimonials/"><span class="text-gray-dark">Reviews</span></a>

							</li>
							<!-- End Link -->
							
							
							
							<!-- Link -->
							<li>
							
								<a class="text-large uk-visible@l" href="#"><span class="text-gray-dark">Blog</span></a>

							</li>
							<!-- End Link -->
	
							<!-- Link -->
							<li>
							
								<a class="uk-visible@l" href="#">Pages</a>
								
								<div class="bg-black all-border border-1px border-color-gray-extra-dark" data-uk-dropdown>
									
									<!-- Dropdown Links -->
									<ul class="uk-nav uk-navbar-dropdown-nav">
				
										<li><a href="/services/">Services</a></li>
										<li><a href="/process/">Process</a></li>
										<li><a href="/gallery/">Gallery</a></li>
										<li><a href="/pricing/">Pricing</a></li>
										
										<li><a href="/testimonials/" class="no-margin no-padding">Testimonials</a></li>
										
									</ul>
									<!-- End Dropdown Links -->
									
								</div>

							</li>
							
							
							
							<!-- Link -->
							<li>
							
								<a class="text-large uk-visible@l" href="/#contact"><span class="text-gray-dark">Contact</span></a>

							</li>
							<!-- End Link -->
							

							<li><a class="uk-visible@l" href="#"><i class="fab fa-behance behance"></i></a></li>
							
							<li><a class="uk-visible@l" href="#"><i class="fab fa-twitter twitter"></i></a></li>
							
							<li><a class="uk-visible@l" href="#"><i class="fab fa-instagram instagram"></i></a></li>
							
							<li><a class="uk-visible@l" href="#modal-close-default" data-uk-toggle="target: .signup-popup"><span class="text-blue" data-uk-icon="icon: sign-in; ratio: 1"></span></a></li>
		
						</ul>
						<!-- End Links -->
						
						

						<a class="btn btn-small btn-blue border-radius-10 sm-display-table sm-margin-left-right-auto margin-left-20px uk-visible@m" href="#modal-close-default" data-uk-toggle="target: .contact-form-popup">Get instant quote</a>

						
						
						<!-- Modal Pop Up -->
						<div class="signup-popup" data-uk-modal>
						
							<!-- Modal Container -->
							<div class="uk-modal-dialog uk-margin-auto-vertical width-400px page-title-small text-center">
								
								<button class="uk-modal-close-default" type="button" data-uk-close></button>
								
								

								<!-- Newsletter Form -->
								<form class="padding-50px bg-white text-left">
								
									<!-- Title -->
									<h6 class="uk-modal-title margin-bottom-20px text-large text-weight-600 text-blue">Log-in to your account or sign up!</h6>
									

									<p class="text-weight-400 text-gray-dark margin-bottom-20px"><span class="text-blue margin-right-10px" data-uk-icon="icon: info; ratio: 1"></span> By using this form you are accepting our <a href="#" class="text-underline">privacy policy.</a></p>
									
									
									<!-- Input -->
									<div class="uk-inline margin-bottom-15px width-100" data-uk-tooltip="Email">
									
										<span class="uk-form-icon" data-uk-icon="icon: mail"></span>
										
										<input class="uk-input bg-transparent" type="text">
										
									</div>
									<!-- End Input -->


									<!-- Input -->
									<div class="uk-inline margin-bottom-15px width-100" data-uk-tooltip="Password">
									
										<span class="uk-form-icon" data-uk-icon="icon: user"></span>
										
										<input class="uk-input bg-transparent" type="text">
										
									</div>
									<!-- End Input -->
									
									<!-- Button -->
									<a class="btn btn-medium btn-blue border-radius-10 sm-margin-left-right-auto sm-display-table" href="#">Submit</a>
									
								</form>
								<!-- End Newsletter Form -->

							</div>
							<!-- End Modal Container -->
							
						</div>
						<!-- End Modal Pop Up -->
					
					</div>
					<!-- End Navigation Right Side -->
					
				</nav>
				<!-- End Header Container -->
				
			</div>
			<!-- End Header Options -->
		
		</div>
		<!-- End Header -->

