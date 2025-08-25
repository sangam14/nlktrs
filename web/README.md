# NLKTRS Web Demo

A modern web interface demonstrating NLKTRS (Natural Language Processing Toolkit for Rust) running in the browser via WebAssembly.

## Features

- **Real-time Text Processing**: Process text instantly in the browser
- **Multiple NLP Tasks**: Tokenization, stemming, POS tagging, sentiment analysis, NER
- **Modern UI**: Responsive design with beautiful gradients and animations
- **No Server Required**: Everything runs client-side using WebAssembly

## Quick Start

### Prerequisites

- Rust toolchain (latest stable)
- `wasm-pack` (install with `cargo install wasm-pack`)
- Python 3 (for development server)
- Modern web browser with WebAssembly support

### Build and Run

1. **Build the WASM module:**
   ```bash
   cd web
   npm run build
   ```

2. **Start the development server:**
   ```bash
   npm run serve
   ```

3. **Open your browser:**
   Navigate to `http://localhost:8080`

### Alternative: One-command setup

```bash
cd web
npm run start
```

## Usage

1. **Enter Text**: Type or paste text into the input area
2. **Process**: Click "Process Text" or press Ctrl+Enter
3. **View Results**: See analysis results in real-time:
   - Text statistics (word count, character count, etc.)
   - Tokenized words
   - Stemmed words
   - Part-of-speech tags
   - Sentiment analysis
   - Named entity recognition

## Example Input

Try this sample text:
```
John Doe works at Acme Corporation in New York. He loves his job and is very happy with the company culture. The team is amazing and the work environment is excellent.
```

## Technical Details

### Architecture

- **Frontend**: Vanilla JavaScript with modern ES6+ features
- **Backend**: Rust compiled to WebAssembly
- **Communication**: Direct function calls between JS and WASM
- **Styling**: CSS Grid and Flexbox for responsive design

### Performance

- **Fast Processing**: WebAssembly provides near-native performance
- **No Network Calls**: All processing happens locally
- **Small Bundle**: Optimized WASM binary size
- **Instant Results**: Real-time text analysis

### Browser Support

- Chrome 57+
- Firefox 52+
- Safari 11+
- Edge 79+

## Development

### Project Structure

```
web/
├── index.html          # Main web interface
├── package.json        # NPM configuration
├── README.md          # This file
└── pkg/               # Generated WASM package (after build)
    ├── nlktrs.js      # JavaScript bindings
    ├── nlktrs_bg.wasm # WebAssembly binary
    └── package.json   # WASM package metadata
```

### Customization

#### Styling
Modify the CSS in `index.html` to customize the appearance:
- Color scheme: Update CSS custom properties
- Layout: Modify grid and flexbox properties
- Animations: Adjust transition timings

#### Functionality
Add new NLP features by:
1. Implementing them in `src/wasm.rs`
2. Adding UI elements in `index.html`
3. Connecting them in the JavaScript code

### Building for Production

```bash
# Build optimized WASM
wasm-pack build ../ --target web --out-dir pkg --release

# Serve with any static file server
python3 -m http.server 8080
# or
npx serve .
```

## Troubleshooting

### Common Issues

1. **WASM module fails to load**
   - Ensure you're using a modern browser
   - Check that the build completed successfully
   - Verify the `pkg/` directory exists

2. **Build errors**
   - Update Rust toolchain: `rustup update`
   - Reinstall wasm-pack: `cargo install wasm-pack --force`
   - Clear build cache: `cargo clean`

3. **CORS issues**
   - Use a local development server (not file:// protocol)
   - Ensure the server serves the correct MIME types

### Debug Mode

Enable debug logging by opening browser console and running:
```javascript
localStorage.setItem('debug', 'true');
```

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Test the web demo
5. Submit a pull request

## License

MIT License - see the main project LICENSE file for details.
