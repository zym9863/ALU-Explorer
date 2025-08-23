import Home from './pages/Home.svelte'
import ArithmeticCalculator from './pages/ArithmeticCalculator.svelte'
import CircuitSimulator from './pages/CircuitSimulator.svelte'

/**
 * 应用路由配置
 * 
 * 定义了应用的所有页面路由
 */
export const routes = {
  '/': Home,
  '/arithmetic': ArithmeticCalculator,
  '/circuit': CircuitSimulator,
}
