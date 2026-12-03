import { mount } from 'svelte'
import './app.css'
import './theme.css'
import { applyTheme, loadTheme } from './lib/theme.js'
import App from './App.svelte'

// Theme vor dem ersten Rendern setzen, damit nichts aufblitzt
applyTheme(loadTheme())

const app = mount(App, {
  target: document.getElementById('app'),
})

export default app
